//! 튜토리얼 화면 그리기. 내용은 tutorial.rs가 만들고, 여기서는 칸에 맞춰 줄을 나누고 그린다.
//!
//! 설명과 Rust/Python 대비가 기본이다. c로 청구 한 건과 코드를 함께 본다.
//! 키 안내 줄은 tui.rs가 그린다.
//! x를 누르면 코드 자리에 "직접 해 보기"가 나온다: 왼쪽 Rust 컴파일 에러, 오른쪽 Python 실행 결과(둘 다 저장한 실제 출력).

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::tutorial::{anchors, items, level_label, region_label, snippet, steps, track, tryit, Item, Region, Step, TRACKED_ID};

pub fn width(s: &str) -> usize {
    Span::raw(s).width()
}

/// 칸 수 기준으로 글자 단위로 나눈다. 코드와 컴파일러 출력용.
pub fn hard_wrap(s: &str, cols: usize) -> Vec<String> {
    let cols = cols.max(1);
    let mut out = Vec::new();
    let mut current = String::new();
    let mut used = 0;
    for (i, ch) in s.char_indices() {
        let w = width(&s[i..i + ch.len_utf8()]);
        if used + w > cols && !current.is_empty() {
            out.push(std::mem::take(&mut current));
            used = 0;
        }
        current.push(ch);
        used += w;
    }
    out.push(current);
    out
}

/// 띄어쓰기 단위로 나눈다. 설명 글용. 한 낱말이 한 줄보다 길면 글자 단위로 자른다.
pub fn word_wrap(s: &str, cols: usize) -> Vec<String> {
    wrap_widths(s, cols, cols)
}

fn dim() -> Style {
    Style::new().fg(Color::DarkGray)
}

/// 앞에 붙는 꼬리표(예: "Python  ")와 함께 띄어쓰기 단위로 나눈다. 이어지는 줄은 꼬리표 폭만큼 들여 쓴다.
fn labeled(label: &'static str, color: Color, text: &str, cols: usize) -> Vec<Line<'static>> {
    let pad = width(label);
    word_wrap(text, cols.saturating_sub(pad).max(10))
        .into_iter()
        .enumerate()
        .map(|(i, part)| {
            let head = if i == 0 {
                Span::styled(label, Style::new().fg(color).add_modifier(Modifier::BOLD))
            } else {
                Span::raw(" ".repeat(pad))
            };
            Line::from(vec![head, Span::raw(part)])
        })
        .collect()
}

/// 대비 줄 머리말. 괄호 안 두 칸이 무엇인지 알려 준다.
pub const CONTRAST_HEAD: &str = "같은 실수를 하면 (언제 알게 되나, 누가 막아 주나)";

/// 설명 칸의 줄들: 설명, Rust/Python 대비, Python의 보완 수단.
pub fn explain_rows(step: &Step, cols: usize) -> Vec<Line<'static>> {
    let mut rows = Vec::new();
    for text in &step.explain {
        rows.extend(labeled("• ", Color::Cyan, text, cols));
    }
    rows.push(Line::styled(CONTRAST_HEAD, dim()));
    rows.extend(labeled("Rust    ", Color::LightRed, &step.rust_vs.line(), cols));
    rows.extend(labeled("Python  ", Color::LightBlue, &step.python_vs.line(), cols));
    if !step.note.is_empty() {
        rows.extend(labeled("참고    ", Color::Gray, &step.note, cols));
    }
    rows
}

pub fn track_rows(step: &Step, cols: usize) -> Vec<Line<'static>> {
    track(&step.number)
        .iter()
        .flat_map(|line| labeled("  ", Color::Gray, line, cols))
        .collect()
}

/// 띄어쓰기 단위로 접는다. 첫 줄은 first칸, 나머지는 rest칸. 한 낱말이 한 줄보다 길 때만 글자 단위로 자른다.
fn wrap_widths(text: &str, first: usize, rest: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split(' ') {
        let room = if out.is_empty() { first } else { rest };
        let candidate = if current.is_empty() { word.to_string() } else { format!("{} {}", current, word) };
        if width(&candidate) <= room {
            current = candidate;
            continue;
        }
        if !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
        let room = if out.is_empty() { first } else { rest };
        let mut pieces = hard_wrap(word, room);
        current = pieces.pop().unwrap_or_default();
        out.extend(pieces);
    }
    out.push(current);
    out
}

/// 앞부분 head는 첫 줄에 그대로 두고, 나머지를 접는다. 이어지는 줄은 hang칸 들여 쓴다.
fn hang(head: &str, body: &str, hang: usize, cols: usize) -> Vec<String> {
    let first = cols.saturating_sub(width(head)).max(8);
    let rest = cols.saturating_sub(hang).max(8);
    wrap_widths(body, first, rest)
        .into_iter()
        .enumerate()
        .map(|(i, piece)| if i == 0 { format!("{}{}", head, piece) } else { format!("{}{}", " ".repeat(hang), piece) })
        .collect()
}

/// 코드 한 줄을 접는다. 첫 줄은 원래 들여쓰기 그대로, 이어지는 줄은 두 칸 더 들인다.
pub fn code_wrap(line: &str, cols: usize) -> Vec<String> {
    let body = line.trim_start_matches(' ');
    let indent = line.len() - body.len();
    hang(&line[..indent], body, indent + 2, cols)
}

/// 컴파일러 출력 한 줄을 접는다. " 76 |     코드"처럼 줄 번호 칸이 있으면 이어지는 줄을 "| " 뒤에 맞춘다.
pub fn output_wrap(line: &str, cols: usize) -> Vec<String> {
    let bar = line.find('|').filter(|&i| line[..i].chars().all(|c| c == ' ' || c.is_ascii_digit()));
    let Some(i) = bar else { return code_wrap(line, cols) };
    let rest = &line[i + 1..];
    let body = rest.trim_start_matches(' ');
    let head = &line[..line.len() - body.len()];
    hang(head, body, (i + 2).min(width(head)), cols)
}

fn gutter_of(items: &[Item]) -> usize {
    items
        .iter()
        .map(|it| match it {
            Item::Code(n, _) => n.to_string().len(),
            Item::Gap(_) => 1,
        })
        .max()
        .unwrap_or(1)
}

/// 코드 칸의 한 줄(구분 줄 또는 코드 줄)을 화면 줄로. 강조 줄은 ▶ 표시와 노란 글자.
fn item_rows(item: &Item, gutter: usize, cols: usize, highlight: bool) -> Vec<Line<'static>> {
    let body = cols.saturating_sub(gutter + 3).max(8);
    match item {
        Item::Gap(label) => code_wrap(&format!("{:>w$} ⋮ {}", "", label, w = gutter), cols)
            .into_iter()
            .map(|t| Line::styled(t, dim()))
            .collect(),
        Item::Code(number, text) => code_wrap(text, body)
            .into_iter()
            .enumerate()
            .map(|(m, piece)| {
                let n = if m == 0 { format!("{:>w$}", number, w = gutter) } else { " ".repeat(gutter) };
                let (bar, style) = if highlight {
                    (Span::styled(" ▶ ", Style::new().fg(Color::Yellow)), Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD))
                } else {
                    (Span::styled(" │ ", dim()), Style::new())
                };
                Line::from(vec![Span::styled(n, dim()), bar, Span::styled(piece, style)])
            })
            .collect(),
    }
}

fn blank_row(gutter: usize) -> Line<'static> {
    Line::from(vec![Span::raw(" ".repeat(gutter)), Span::styled(" │ ", dim())])
}

/// 코드 나란히 보기: (왼쪽 Rust 줄들, 오른쪽 Python 줄들). steps.txt의 짝은 같은 높이에 오도록 짧은 쪽에 빈 줄을 넣는다.
pub fn code_columns(step: &Step, rust_cols: usize, python_cols: usize) -> (Vec<Line<'static>>, Vec<Line<'static>>) {
    let rust = items(&snippet(&step.number, true));
    let python = items(&snippet(&step.number, false));
    let marks = anchors(step).unwrap_or_default();
    let lit_r: Vec<usize> = marks.iter().filter(|m| m.2).filter_map(|m| m.0).collect();
    let lit_p: Vec<usize> = marks.iter().filter(|m| m.2).filter_map(|m| m.1).collect();
    let (gr, gp) = (gutter_of(&rust), gutter_of(&python));
    let rows_r = |i: usize| item_rows(&rust[i], gr, rust_cols, lit_r.contains(&i));
    let rows_p = |j: usize| item_rows(&python[j], gp, python_cols, lit_p.contains(&j));
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let (mut i, mut j) = (0, 0);
    let even = |left: &mut Vec<Line<'static>>, right: &mut Vec<Line<'static>>| {
        while left.len() < right.len() {
            left.push(blank_row(gr));
        }
        while right.len() < left.len() {
            right.push(blank_row(gp));
        }
    };
    for (r, p) in marks.iter().filter_map(|m| Some((m.0?, m.1?))) {
        left.extend((i..r).flat_map(rows_r));
        right.extend((j..p).flat_map(rows_p));
        even(&mut left, &mut right);
        left.extend(rows_r(r));
        right.extend(rows_p(p));
        even(&mut left, &mut right);
        (i, j) = (r + 1, p + 1);
    }
    left.extend((i..rust.len()).flat_map(rows_r));
    right.extend((j..python.len()).flat_map(rows_p));
    (left, right)
}

/// 저장한 cargo check 출력. 에러 줄은 빨강, 위치 줄은 하늘색, 바꾼 줄은 노랑.
pub fn rust_try_rows(number: &str, cols: usize) -> Vec<Line<'static>> {
    let Some((rust, _, _)) = tryit(number) else { return Vec::new() };
    let mut rows = Vec::new();
    for line in rust.lines() {
        let style = if line.starts_with("error") {
            Style::new().fg(Color::LightRed).add_modifier(Modifier::BOLD)
        } else if line.trim_start().starts_with("-->") {
            Style::new().fg(Color::Cyan)
        } else if line.starts_with("바꾼 곳") || line.starts_with("+ ") || line.starts_with("(소스") {
            Style::new().fg(Color::Yellow)
        } else if line.starts_with("- ") || line.starts_with("$ ") {
            dim()
        } else {
            Style::new()
        };
        rows.extend(output_wrap(line, cols).into_iter().map(|t| Line::styled(t, style)));
    }
    rows
}

/// Python 쪽: 실수한 줄과 실제 실행 출력. 돌려주는 값: (머리 줄들, 출력 줄들). 넘치면 출력의 끝을 남긴다.
pub fn python_try_rows(number: &str, cols: usize) -> (Vec<Line<'static>>, Vec<Line<'static>>) {
    let Some((_, mistakes, output)) = tryit(number) else { return (Vec::new(), Vec::new()) };
    let mut head = vec![Line::styled(format!("실수한 줄 (concepts/tryit/{}.py):", number), dim())];
    for m in mistakes {
        head.extend(code_wrap(m, cols).into_iter().map(|t| Line::styled(t, Style::new().fg(Color::Yellow))));
    }
    head.push(Line::styled(format!("$ python3 -I concepts/tryit/{}.py", number), dim()));
    let lines: Vec<&str> = output.lines().collect();
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let style = if i + 1 == lines.len() {
            Style::new().fg(Color::LightBlue).add_modifier(Modifier::BOLD)
        } else {
            Style::new()
        };
        out.extend(code_wrap(line, cols).into_iter().map(|t| Line::styled(t, style)));
    }
    (head, out)
}

/// 넘치면 앞쪽을 남기고 마지막 줄에 "… N줄 더"를 쓴다.
fn keep_head(mut rows: Vec<Line<'static>>, height: usize, more: &str) -> Vec<Line<'static>> {
    if rows.len() > height && height > 0 {
        let hidden = rows.len() - (height - 1);
        rows.truncate(height - 1);
        rows.push(Line::styled(format!("… {}줄 더 ({})", hidden, more), dim()));
    }
    rows
}

fn pane(title: String, color: Color) -> Block<'static> {
    Block::bordered()
        .title(title)
        .border_style(Style::new().fg(color))
}

/// 제목이 칸보다 길면 짧은 쪽을 쓴다.
fn fit_title(long: String, short: String, cols: usize) -> String {
    if width(&long) + 2 <= cols {
        long
    } else {
        short
    }
}

fn short_label(regions: &[Region]) -> String {
    region_label(regions).rsplit('/').next().unwrap_or_default().to_string()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    None,
    Code,
    Try,
}

/// 튜토리얼 화면(제목 줄과 키 안내 줄 사이). step 0은 목차.
pub fn draw(frame: &mut Frame, area: Rect, step: usize, detail: Detail) {
    let all = steps();
    if step == 0 || step > all.len() {
        draw_contents(frame, area);
        return;
    }
    let s = &all[step - 1];
    let inner = area.width.saturating_sub(2) as usize;
    let explain = explain_rows(s, inner);
    let tracked = if detail == Detail::Code { track_rows(s, inner) } else { Vec::new() };
    let explain_h = explain.len() as u16 + 2;
    let track_h = if detail != Detail::Code { 0 } else { tracked.len() as u16 + 2 };
    let [top, middle, body] = Layout::vertical([
        Constraint::Length(explain_h),
        Constraint::Length(track_h),
        Constraint::Min(6),
    ])
    .areas(area);

    let title = format!(" {}/{} {} ({}) ", s.number, all.len(), s.title, level_label(&s.level));
    frame.render_widget(
        Paragraph::new(explain).block(pane(title, Color::Cyan)),
        top,
    );
    if detail == Detail::Code {
        let title = format!(" 청구 한 건 따라가기: {} (실손, 185,300원), Rust에서 실제로 나온 값 ", TRACKED_ID);
        let short = format!(" 따라가기: {}, Rust 실제 값 ", TRACKED_ID);
        let title = fit_title(title, short, middle.width as usize);
        frame.render_widget(Paragraph::new(tracked).block(pane(title, Color::Green)), middle);
        draw_code(frame, body, s);
    } else if detail == Detail::Try {
        draw_try(frame, body, s);
    }
}

fn draw_code(frame: &mut Frame, area: Rect, s: &Step) {
    let [left, right] = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);
    let (rust_rows, python_rows) = code_columns(s, left.width.saturating_sub(2) as usize, right.width.saturating_sub(2) as usize);
    for (rect, rust, rows) in [(left, true, rust_rows), (right, false, python_rows)] {
        let regions = snippet(&s.number, rust);
        let rows = keep_head(rows, rect.height.saturating_sub(2) as usize, "소스에서 보세요");
        let (name, color) = if rust { ("Rust", Color::LightRed) } else { ("Python", Color::LightBlue) };
        let title = fit_title(
            format!(" {} {} ", name, region_label(&regions)),
            format!(" {} {} ", name, short_label(&regions)),
            rect.width as usize,
        );
        frame.render_widget(Paragraph::new(rows).block(pane(title, color)), rect);
    }
}

/// 직접 해 보기: 왼쪽 Rust 컴파일 에러, 오른쪽 Python 실행 결과(둘 다 미리 실행해 저장한 실제 출력).
pub fn try_layout(area: Rect) -> (Rect, Rect) {
    let [l, r] = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);
    (l, r)
}

fn draw_try(frame: &mut Frame, area: Rect, s: &Step) {
    let (rust_area, py_area) = try_layout(area);
    let cols = rust_area.width.saturating_sub(2) as usize;
    let more = format!("concepts/tryit/{}-rust.txt", s.number);
    let rows = keep_head(rust_try_rows(&s.number, cols), rust_area.height.saturating_sub(2) as usize, &more);
    let title = fit_title(
        String::from(" Rust: 컴파일 에러 (cargo check 실제 출력, 저장) "),
        String::from(" Rust: 컴파일 에러 "),
        rust_area.width as usize,
    );
    frame.render_widget(Paragraph::new(rows).block(pane(title, Color::LightRed)), rust_area);

    let cols = py_area.width.saturating_sub(2) as usize;
    let (head, out) = python_try_rows(&s.number, cols);
    let room = py_area.height.saturating_sub(2) as usize;
    let mut rows = head;
    let left = room.saturating_sub(rows.len());
    if out.len() > left && left > 0 {
        rows.push(Line::styled(format!("… 앞 {}줄 생략", out.len() - (left - 1)), dim()));
        rows.extend(out[out.len() - (left - 1)..].iter().cloned());
    } else {
        rows.extend(out);
    }
    let title = fit_title(
        String::from(" Python: 같은 실수의 실행 결과 (실제 출력, 저장) "),
        String::from(" Python: 실행 결과 "),
        py_area.width as usize,
    );
    frame.render_widget(Paragraph::new(rows).block(pane(title, Color::LightBlue)), py_area);
}

/// 0단계: 목차.
pub fn contents_rows(cols: usize) -> Vec<Line<'static>> {
    let mut rows = Vec::new();
    let intro = [
        "청구 처리기 코드에 실제로 쓰인 Rust 개념을 한 단계에 하나씩 봅니다. 같은 실수를 Python으로 하면 어떻게 되는지도 나란히 봅니다.",
        "단계에서 c를 누르면 청구 한 건과 두 언어의 코드가 나옵니다. x를 누르면 같은 실수의 결과가 나옵니다. 같은 키로 닫습니다.",
        "튜토리얼은 속도를 다루지 않습니다. 속도 비교는 대시보드와 측정 화면(b)에서 봅니다.",
        "따라가는 청구: CLM00000009 (시드 42 데이터 10번 줄, 실손, 185,300원, 서류 완료). 모든 단계에서 같은 청구를 봅니다.",
    ];
    for text in intro {
        rows.extend(labeled("• ", Color::Cyan, text, cols));
    }
    rows.push(Line::from(""));
    for s in steps() {
        let name = format!("{:>2}. {}", s.number.trim_start_matches('0'), s.title);
        let pad = 32usize.saturating_sub(width(&name));
        let color = match s.level.as_str() {
            "배운것" | "1주차" | "3주차" | "4주차" => Color::Green,
            "일부" => Color::Yellow,
            _ => Color::Gray,
        };
        rows.push(Line::from(vec![
            Span::raw(format!("  {}{}", name, " ".repeat(pad))),
            Span::styled(level_label(&s.level), Style::new().fg(color)),
        ]));
    }
    rows.push(Line::from(""));
    rows.extend(labeled(
        "  ",
        Color::Gray,
        "Enter나 →: 1단계부터. 숫자 키: 그 단계로 바로 (10~14단계는 두 숫자를 1초 안에). t나 Esc: 대시보드로.",
        cols,
    ));
    rows
}

fn draw_contents(frame: &mut Frame, area: Rect) {
    let cols = area.width.saturating_sub(2) as usize;
    let block = pane(String::from(" Rust 개념 튜토리얼: 목차 "), Color::Cyan);
    frame.render_widget(Paragraph::new(contents_rows(cols)).block(block), area);
}
