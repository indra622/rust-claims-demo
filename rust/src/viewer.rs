//! 데이터 뷰어 (대시보드에서 v). CSV 줄을 표로 보고, 줄마다 판정과 이유를 보여 준다.
//!
//! 판정은 앱의 실제 처리 함수(parse_line, process_claim)를 그대로 불러서 만든다.
//! 뷰어용으로 규칙을 따로 짜지 않는다. 규칙이 두 군데 있으면 언젠가 어긋나기 때문이다.
//! process_claim이 집계표의 어느 칸을 늘렸는지 보고 판정을 읽는다.
//! Python 판(python/claims/viewer.py)도 같은 방법, 같은 문장을 쓴다.

use std::cell::Cell;
use std::time::Instant;

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};
use ratatui::Frame;

use crate::comma;
use crate::model::Product;
use crate::parse::{parse_line, ParseError};
use crate::process::{process_claim, Tally};
use crate::tutorial::TRACKED_ID;
use crate::tutorial_view::width;

/// 판정 네 가지. 걸러 보기(f)는 전체 -> 지급 -> 반려 -> 정밀 심사 -> 오류 순서로 돈다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Paid,
    Rejected,
    Review,
    Error,
}

pub const KINDS: [Kind; 4] = [Kind::Paid, Kind::Rejected, Kind::Review, Kind::Error];

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Paid => "지급",
            Kind::Rejected => "반려",
            Kind::Review => "정밀 심사",
            Kind::Error => "오류",
        }
    }

    fn color(self) -> Color {
        match self {
            Kind::Paid => Color::Green,
            Kind::Rejected => Color::Yellow,
            Kind::Review => Color::Magenta,
            Kind::Error => Color::Red,
        }
    }

    fn index(self) -> usize {
        KINDS.iter().position(|k| *k == self).expect("KINDS에 모두 있음")
    }
}

/// 3000000 -> "300만 원", 20000000 -> "2,000만 원"
fn man_won(n: u64) -> String {
    format!("{}만 원", comma(n / 10_000))
}

/// 판정과, 이유를 만드는 데 필요한 값. 이유 문장은 화면에 보이는 줄만 만든다.
enum Outcome {
    Broken(ParseError),
    Counted { kind: Kind, product: Product, paid: u64 },
}

fn classify(line: &str) -> Outcome {
    let claim = match parse_line(line) {
        Ok(claim) => claim,
        Err(e) => return Outcome::Broken(e),
    };
    let product = claim.product; // Product는 Copy라 claim을 넘긴 뒤에도 쓸 수 있다
    let mut tally = Tally::default();
    process_claim(claim, &mut tally); // claim은 여기로 이동한다
    let kind = if tally.paid > 0 {
        Kind::Paid
    } else if tally.rejected > 0 {
        Kind::Rejected
    } else {
        Kind::Review
    };
    Outcome::Counted { kind, product, paid: tally.paid }
}

/// 한 줄의 판정. 전체 줄을 걸러 볼 때 쓴다(이유 문장은 만들지 않음).
pub fn kind_of(line: &str) -> Kind {
    match classify(line) {
        Outcome::Broken(_) => Kind::Error,
        Outcome::Counted { kind, .. } => kind,
    }
}

/// 한 줄의 판정과 이유.
pub fn judge(line: &str) -> (Kind, String) {
    match classify(line) {
        Outcome::Broken(e) => (Kind::Error, e.message()),
        Outcome::Counted { kind, product, paid } => {
            let limit = man_won(product.review_limit());
            let reason = match kind {
                Kind::Paid if paid > 1 => format!("{} 기준 {} 이하라 지급 (같은 승인서로 {}번 지급)", product.label(), limit, paid),
                Kind::Paid => format!("{} 기준 {} 이하라 지급", product.label(), limit),
                Kind::Rejected => String::from("서류 누락이라 반려"),
                Kind::Review => format!("{} 기준 {} 초과라 정밀 심사", product.label(), limit),
                Kind::Error => unreachable!("깨진 줄은 위에서 처리함"),
            };
            (kind, reason)
        }
    }
}

/// 파일 내용과 데이터 줄의 시작 위치. 데이터 줄 i는 파일의 i + 2번 줄이다(1번 줄은 머리줄).
pub struct Data {
    text: String,
    starts: Vec<usize>,
}

impl Data {
    pub fn from_text(text: String) -> Data {
        let mut starts = Vec::new();
        let body_end = if text.ends_with('\n') { text.len() - 1 } else { text.len() };
        if let Some(first) = text[..body_end].find('\n') {
            starts.push(first + 1);
            for (i, b) in text.as_bytes()[first + 1..body_end].iter().enumerate() {
                if *b == b'\n' {
                    starts.push(first + 1 + i + 1);
                }
            }
        }
        Data { text, starts }
    }

    pub fn len(&self) -> usize {
        self.starts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.starts.is_empty()
    }

    /// 데이터 줄 i (줄 끝의 \r은 뺌). parse::data_lines와 같은 줄을 돌려준다.
    pub fn line(&self, i: usize) -> &str {
        let body_end = if self.text.ends_with('\n') { self.text.len() - 1 } else { self.text.len() };
        let end = self.starts.get(i + 1).map(|s| s - 1).unwrap_or(body_end);
        let line = &self.text[self.starts[i]..end];
        line.strip_suffix('\r').unwrap_or(line)
    }
}

/// 전체 줄을 한 번 판정한 결과. f를 처음 누를 때 만든다.
struct Scan {
    kinds: Vec<Kind>,
    counts: [u64; 4],
    secs: f64,
}

pub struct Viewer {
    data: Result<Data, String>,
    scan: Option<Scan>,
    filter: Option<Kind>,
    /// 걸러 볼 때 맞는 데이터 줄 번호 목록. 전체를 볼 때는 비워 둔다.
    matches: Vec<u32>,
    /// 지금 고른 줄: 보이는 목록(전체 또는 걸러 본 목록) 안의 순서
    pos: usize,
    top: Cell<usize>,
    page: Cell<usize>,
    /// 마지막으로 직접 고른 데이터 줄(이동 키, g, c). 걸러 보기를 바꿀 때 이 줄부터 찾는다.
    /// 그래서 g 9804 뒤 f를 여러 번 눌러도 "오류"에서 9804번 줄로 돌아온다.
    anchor: usize,
    /// g를 누른 뒤 입력 중인 줄 번호
    goto: Option<String>,
    note: String,
    /// 마지막 걸러 보기에 걸린 시간(초)
    pub last_filter_secs: Option<f64>,
}

impl Viewer {
    pub fn open(path: &str) -> Viewer {
        let t0 = Instant::now();
        let data = std::fs::read_to_string(path).map(Data::from_text).map_err(|e| format!("{}: {}", path, e));
        let note = match &data {
            Ok(d) => format!("{}줄을 읽음 ({:.2}초)", comma(d.len() as u64), t0.elapsed().as_secs_f64()),
            Err(e) => format!("읽지 못함: {}", e),
        };
        Viewer {
            data,
            scan: None,
            filter: None,
            matches: Vec::new(),
            pos: 0,
            top: Cell::new(0),
            page: Cell::new(20),
            anchor: 0,
            goto: None,
            note,
            last_filter_secs: None,
        }
    }

    fn total(&self) -> usize {
        self.data.as_ref().map(|d| d.len()).unwrap_or(0)
    }

    /// 보이는 목록의 길이
    fn shown(&self) -> usize {
        if self.filter.is_some() { self.matches.len() } else { self.total() }
    }

    /// 보이는 목록의 k번째가 몇 번째 데이터 줄인지
    fn index_at(&self, k: usize) -> usize {
        if self.filter.is_some() { self.matches[k] as usize } else { k }
    }

    fn ensure_scan(&mut self) {
        if self.scan.is_some() {
            return;
        }
        let Ok(data) = &self.data else { return };
        let t0 = Instant::now();
        let mut counts = [0u64; 4];
        let kinds: Vec<Kind> = (0..data.len())
            .map(|i| {
                let k = kind_of(data.line(i));
                counts[k.index()] += 1;
                k
            })
            .collect();
        self.scan = Some(Scan { kinds, counts, secs: t0.elapsed().as_secs_f64() });
    }

    /// f: 걸러 보기를 다음 판정으로 바꾼다. 지금 줄과 가장 가까운(같거나 뒤의) 맞는 줄로 간다.
    pub fn next_filter(&mut self) {
        if self.data.is_err() {
            return;
        }
        let t0 = Instant::now();
        let here = self.anchor;
        self.ensure_scan();
        self.filter = match self.filter {
            None => Some(KINDS[0]),
            Some(Kind::Error) => None,
            Some(k) => Some(KINDS[k.index() + 1]),
        };
        self.matches.clear();
        if let (Some(want), Some(scan)) = (self.filter, &self.scan) {
            self.matches = scan.kinds.iter().enumerate().filter(|(_, k)| **k == want).map(|(i, _)| i as u32).collect();
        }
        self.jump_to_index(here);
        let secs = t0.elapsed().as_secs_f64();
        self.last_filter_secs = Some(secs);
        self.note = format!("걸러 보기를 바꾸는 데 {:.3}초", secs);
    }

    /// 데이터 줄 index로 간다. 걸러 보는 중이면 그 줄이나 그 뒤의 첫 맞는 줄로 간다.
    fn jump_to_index(&mut self, index: usize) {
        let shown = self.shown();
        if shown == 0 {
            self.pos = 0;
            return;
        }
        self.pos = if self.filter.is_some() {
            self.matches.partition_point(|m| (*m as usize) < index).min(shown - 1)
        } else {
            index.min(shown - 1)
        };
        let page = self.page.get().max(1);
        self.top.set(self.pos.saturating_sub(page / 3));
    }

    /// 파일 줄 번호로 간다(머리줄이 1번 줄, 첫 데이터 줄이 2번 줄).
    pub fn goto_line(&mut self, file_line: usize) {
        self.jump_to_index(file_line.saturating_sub(2));
        self.anchor = file_line.saturating_sub(2);
        let at = if self.shown() > 0 { self.index_at(self.pos) + 2 } else { 0 };
        self.note = if at == file_line {
            format!("{}번 줄로 감", comma(file_line as u64))
        } else {
            format!("{}번 줄은 지금 걸러 보기에 없어 {}번 줄로 감", comma(file_line as u64), comma(at as u64))
        };
    }

    /// c: 튜토리얼에서 따라가는 청구로. 걸러 보기를 풀고 간다.
    pub fn goto_tracked(&mut self) {
        let Ok(data) = &self.data else { return };
        let prefix = format!("{},", TRACKED_ID);
        match (0..data.len()).find(|&i| data.line(i).starts_with(&prefix)) {
            Some(i) => {
                self.filter = None;
                self.matches.clear();
                self.jump_to_index(i);
                self.anchor = i;
                self.note = format!("{}는 {}번 줄", TRACKED_ID, i + 2);
            }
            None => self.note = format!("이 파일에는 {}가 없음", TRACKED_ID),
        }
    }

    fn move_by(&mut self, delta: isize) {
        let shown = self.shown();
        if shown == 0 {
            return;
        }
        let next = (self.pos as isize + delta).clamp(0, shown as isize - 1);
        self.pos = next as usize;
        self.anchor = self.index_at(self.pos);
    }

    /// 키 하나를 처리한다. 대시보드로 돌아가야 하면 true.
    pub fn on_key(&mut self, code: ratatui::crossterm::event::KeyCode) -> bool {
        use ratatui::crossterm::event::KeyCode;
        if let Some(text) = self.goto.as_mut() {
            match code {
                KeyCode::Char(c) if c.is_ascii_digit() && text.len() < 9 => text.push(c),
                KeyCode::Backspace => {
                    text.pop();
                }
                KeyCode::Enter => {
                    let n = text.parse::<usize>().unwrap_or(0);
                    self.goto = None;
                    if n >= 2 {
                        self.goto_line(n);
                    } else {
                        self.note = String::from("데이터 줄은 2번 줄부터입니다");
                    }
                }
                KeyCode::Esc => self.goto = None,
                _ => {}
            }
            return false;
        }
        let page = self.page.get().max(1) as isize;
        match code {
            KeyCode::Esc | KeyCode::Char('v') => return true,
            KeyCode::Up | KeyCode::Char('k') => self.move_by(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_by(1),
            KeyCode::PageUp => self.move_by(-page),
            KeyCode::PageDown | KeyCode::Char(' ') => self.move_by(page),
            KeyCode::Home => self.move_by(-(self.shown() as isize)),
            KeyCode::End => self.move_by(self.shown() as isize),
            KeyCode::Char('g') => self.goto = Some(String::new()),
            KeyCode::Char('f') => self.next_filter(),
            KeyCode::Char('c') => self.goto_tracked(),
            _ => {}
        }
        false
    }

    pub fn typing(&self) -> bool {
        self.goto.is_some()
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        let [head, table, detail] =
            Layout::vertical([Constraint::Length(6), Constraint::Min(5), Constraint::Length(5)]).areas(area);
        self.draw_head(frame, head);
        self.draw_table(frame, table);
        self.draw_detail(frame, detail);
    }

    fn draw_head(&self, frame: &mut Frame, area: Rect) {
        let filter = self.filter.map(|k| k.label()).unwrap_or("전체");
        let shown = self.shown();
        let place = if shown == 0 {
            String::from("맞는 줄 없음")
        } else {
            format!("{}번째 / {}건", comma(self.pos as u64 + 1), comma(shown as u64))
        };
        let mut lines = vec![Line::from(vec![
            Span::styled("걸러 보기: ", Style::new().fg(Color::Gray)),
            Span::styled(filter, Style::new().fg(self.filter.map(|k| k.color()).unwrap_or(Color::White)).add_modifier(Modifier::BOLD)),
            Span::raw(format!("  {}  (전체 데이터 {}줄)", place, comma(self.total() as u64))),
        ])];
        match &self.scan {
            Some(s) => {
                let mut spans = vec![Span::raw(format!("전체 판정 ({:.2}초): ", s.secs))];
                for (i, k) in KINDS.iter().enumerate() {
                    if i > 0 {
                        spans.push(Span::styled(" | ", Style::new().fg(Color::DarkGray)));
                    }
                    spans.push(Span::styled(format!("{} {}", k.label(), comma(s.counts[i])), Style::new().fg(k.color())));
                }
                lines.push(Line::from(spans));
            }
            None => lines.push(Line::from(Span::styled(
                "f를 처음 누르면 전체 줄을 한 번 판정합니다. 그 전에는 화면에 보이는 줄만 판정합니다.",
                Style::new().fg(Color::DarkGray),
            ))),
        }
        let status = match &self.goto {
            Some(text) => Line::from(vec![
                Span::styled("줄 번호: ", Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                Span::raw(format!("{}_  (Enter: 가기, Esc: 그만)", text)),
            ]),
            None => Line::from(Span::styled(self.note.clone(), Style::new().fg(Color::Cyan))),
        };
        lines.push(status);
        lines.push(Line::from(Span::styled(
            format!("* 표시 = 튜토리얼에서 따라가는 청구 {} (c로 바로 가기)", TRACKED_ID),
            Style::new().fg(Color::DarkGray),
        )));
        let block = Block::bordered().title(" 데이터 보기 ");
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).block(block), area);
    }

    fn draw_table(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(" 줄마다 판정 (parse_line + process_claim 결과) ");
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let cols = inner.width as usize;
        let rows = (inner.height as usize).saturating_sub(1);
        self.page.set(rows.max(1));
        let mut lines = vec![Line::from(Span::styled(row_text(&HEADER, cols), Style::new().fg(Color::Gray).add_modifier(Modifier::BOLD)))];
        let Ok(data) = &self.data else {
            frame.render_widget(Paragraph::new(self.note.clone()), inner);
            return;
        };
        let shown = self.shown();
        // 고른 줄이 화면 안에 오도록 첫 줄을 맞춘다.
        let mut top = self.top.get();
        if self.pos < top {
            top = self.pos;
        } else if rows > 0 && self.pos >= top + rows {
            top = self.pos + 1 - rows;
        }
        self.top.set(top);
        for k in top..shown.min(top + rows) {
            let i = self.index_at(k);
            let line = data.line(i);
            let (kind, reason) = judge(line);
            let tracked = line.starts_with(TRACKED_ID) && line.as_bytes().get(TRACKED_ID.len()) == Some(&b',');
            let cells = cells_of(i + 2, line, kind, &reason, tracked);
            let mut style = Style::new().fg(kind.color());
            if k == self.pos {
                style = style.add_modifier(Modifier::REVERSED);
            }
            lines.push(Line::from(Span::styled(row_text(&cells, cols), style)));
        }
        frame.render_widget(Paragraph::new(lines), inner);
    }

    fn draw_detail(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(" 고른 줄 ");
        let lines = match &self.data {
            Ok(data) if self.shown() > 0 => {
                let i = self.index_at(self.pos);
                let line = data.line(i);
                let (kind, reason) = judge(line);
                vec![
                    Line::from(format!("{}번 줄 원문: {}", i + 2, if line.is_empty() { "(빈 줄)" } else { line })),
                    Line::from(vec![
                        Span::raw("판정: "),
                        Span::styled(kind.label(), Style::new().fg(kind.color()).add_modifier(Modifier::BOLD)),
                        Span::raw(format!(". 이유: {}", reason)),
                    ]),
                ]
            }
            _ => vec![Line::from("")],
        };
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).block(block), area);
    }
}

/// 표의 칸: (폭, 오른쪽 맞춤). 마지막 "이유" 칸은 남는 폭을 다 쓴다.
const WIDTHS: [(usize, bool); 8] =
    [(1, false), (7, true), (11, false), (6, false), (12, true), (10, false), (6, false), (9, false)];
const HEADER: [&str; 9] = ["", "줄", "청구번호", "상품", "금액(원)", "접수일", "서류", "판정", "이유"];

/// 한 줄의 칸 내용. 깨진 줄은 청구번호부터 서류까지 자리에 원문을 그대로 보여 준다.
fn cells_of(file_line: usize, line: &str, kind: Kind, reason: &str, tracked: bool) -> Vec<String> {
    let mark = if tracked { "*" } else { "" }.to_string();
    let no = file_line.to_string();
    if kind == Kind::Error {
        let raw = if line.is_empty() { String::from("원문: (빈 줄)") } else { format!("원문: {}", line) };
        return vec![mark, no, raw, String::from("\u{0}"), String::new(), String::new(), String::new(), kind.label().to_string(), reason.to_string()];
    }
    let f: Vec<&str> = line.split(',').collect();
    let amount = f[2].parse::<u64>().map(comma).unwrap_or_else(|_| f[2].to_string());
    vec![mark, no, f[0].to_string(), f[1].to_string(), amount, f[3].to_string(), f[4].to_string(), kind.label().to_string(), reason.to_string()]
}

/// 칸 내용을 폭에 맞춰 한 줄로 붙인다. "\0"이 든 칸은 앞 칸이 그 자리까지 이어 쓴다는 뜻이다.
fn row_text<S: AsRef<str>>(cells: &[S], cols: usize) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < cells.len() {
        let text = cells[i].as_ref();
        let (mut w, right) = if i < WIDTHS.len() { WIDTHS[i] } else { (cols.saturating_sub(width(&out)), false) };
        // 이어 쓰는 칸(원문)은 뒤의 "\0" 칸과 빈 칸들의 폭을 합쳐 쓴다.
        let mut j = i + 1;
        if j < cells.len() && cells[j].as_ref() == "\u{0}" {
            while j < WIDTHS.len() && (cells[j].as_ref() == "\u{0}" || cells[j].as_ref().is_empty()) {
                w += 1 + WIDTHS[j].0;
                j += 1;
            }
        }
        out.push_str(&fit(text, w, right));
        if j < cells.len() {
            out.push(' ');
        }
        i = j;
    }
    fit(&out, cols, false)
}

/// 폭 w에 맞춘다. 넘치면 잘라 끝에 "…"를 붙이고, 모자라면 빈칸으로 채운다.
fn fit(text: &str, w: usize, right: bool) -> String {
    let tw = width(text);
    if tw > w {
        let mut out = String::new();
        let mut used = 0;
        for ch in text.chars() {
            let cw = width(ch.encode_utf8(&mut [0; 4]));
            if used + cw + 1 > w {
                break;
            }
            out.push(ch);
            used += cw;
        }
        if w > 0 {
            out.push('…');
            used += 1;
        }
        return out + &" ".repeat(w.saturating_sub(used));
    }
    let pad = " ".repeat(w - tw);
    if right { pad + text } else { text.to_string() + &pad }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::data_lines;

    #[test]
    fn judges_each_kind_with_reason() {
        assert_eq!(judge("CLM00000009,실손,185300,2026-03-02,완료"), (Kind::Paid, String::from("실손 기준 300만 원 이하라 지급")));
        assert_eq!(judge("CLM1,자동차,20000001,2026-03-02,완료"), (Kind::Review, String::from("자동차 기준 2,000만 원 초과라 정밀 심사")));
        assert_eq!(judge("CLM1,화재,999999999,2026-03-02,누락"), (Kind::Rejected, String::from("서류 누락이라 반려")));
        assert_eq!(judge("CLM00009803,상해,약216220,2026-01-18,완료"), (Kind::Error, String::from("금액이 0 이상 정수가 아님 \"약216220\"")));
    }

    #[test]
    fn data_lines_match_parse_data_lines() {
        for text in ["h\na\nb\n", "h\na\r\nb", "h\n", "h", "h\n\nx\n"] {
            let d = Data::from_text(text.to_string());
            let mine: Vec<&str> = (0..d.len()).map(|i| d.line(i)).collect();
            let expected: Vec<&str> = if text.trim_end_matches('\n').contains('\n') { data_lines(text) } else { Vec::new() };
            assert_eq!(mine, expected, "{:?}", text);
        }
    }

    /// 두 앱의 판정이 같은지: 고정 샘플(시드 42 데이터 앞 1,000줄 + 깨진 줄 전부)의 기대 결과와 비교한다.
    /// Python 테스트도 같은 파일과 비교한다. 파일은 tools/viewer_fixture.py가 만든다.
    #[test]
    fn same_verdicts_as_fixture() {
        let csv = include_str!("../../concepts/viewer/sample.csv");
        let expected = include_str!("../../concepts/viewer/expected.tsv");
        let lines = data_lines(csv);
        let rows: Vec<&str> = expected.lines().skip(1).collect();
        assert_eq!(lines.len(), rows.len());
        for (line, row) in lines.iter().zip(rows) {
            let parts: Vec<&str> = row.splitn(4, '\t').collect();
            let (kind, reason) = judge(line);
            assert_eq!((kind.label(), reason.as_str()), (parts[2], parts[3]), "{}", line);
        }
    }

    #[test]
    fn filter_goto_and_tracked() {
        let text = "h\nCLM1,실손,1,2026-01-01,완료\nbad\nCLM00000009,실손,185300,2026-03-02,완료\nCLM2,실손,1,2026-01-01,누락\nbad2\n";
        let mut v = Viewer { data: Ok(Data::from_text(text.to_string())), ..Viewer::open("/없는/파일.csv") };
        v.next_filter(); // 지급
        assert_eq!(v.shown(), 2);
        v.next_filter(); // 반려
        v.next_filter(); // 정밀 심사
        assert_eq!(v.shown(), 0);
        v.next_filter(); // 오류
        assert_eq!(v.matches, vec![1, 4]);
        v.goto_line(4); // 4번 줄은 지급 -> 그 뒤 첫 오류인 6번 줄로
        assert_eq!(v.index_at(v.pos) + 2, 6);
        v.goto_line(3);
        for _ in 0..5 {
            v.next_filter(); // 한 바퀴: 전체, 지급, 반려, 정밀 심사, 오류
        }
        assert_eq!((v.filter, v.index_at(v.pos) + 2), (Some(Kind::Error), 3), "고른 줄(3번)로 돌아와야 함");
        v.goto_tracked();
        assert_eq!((v.filter, v.index_at(v.pos) + 2), (None, 4));
    }

    /// 걸러 보기 시간 재기 (README와 docs/measure.md의 측정 값). VIEWER_TIMING_CSV=파일 cargo test --release viewer_timing -- --ignored --nocapture
    #[test]
    #[ignore]
    fn viewer_timing() {
        let Ok(path) = std::env::var("VIEWER_TIMING_CSV") else { return };
        let t0 = Instant::now();
        let mut v = Viewer::open(&path);
        let open = t0.elapsed().as_secs_f64();
        v.goto_line(9804);
        let mut times = Vec::new();
        for _ in 0..5 {
            v.next_filter(); // 지급, 반려, 정밀 심사, 오류, 전체
            times.push(v.last_filter_secs.unwrap_or(0.0));
        }
        let scan = v.scan.as_ref().map(|s| s.secs).unwrap_or(0.0);
        println!("TIMING rust open={:.3} first_f={:.3} scan={:.3} next_f={:?}", open, times[0], scan, &times[1..]);
    }

    #[test]
    fn row_fits_width() {
        let line = "CLM00000009,자동차,20000001,2026-03-02,완료";
        let (kind, reason) = judge(line);
        let row = row_text(&cells_of(10, line, kind, &reason, true), 93);
        assert_eq!(width(&row), 93);
        let bad = "CLM00009803,상해,약216220,2026-01-18,완료,추가,칸이,아주,많은,줄입니다,더,더,더";
        let (kind, reason) = judge(bad);
        assert_eq!(width(&row_text(&cells_of(9804, bad, kind, &reason, false), 93)), 93);
    }
}
