//! 튜토리얼 화면 그리기. 내용은 tutorial.rs가 만들고, 여기서는 칸에 맞춰 줄을 나누고 그린다.
//!
//! 화면 (위에서 아래로): 설명 | 청구 한 건 따라가기 | Rust 코드 · Python 코드 (좌우) | (키 안내는 tui.rs)
//! x를 누르면 코드 자리에 "직접 해 보기"(저장한 cargo check 출력과 Python 실행 결과)가 나온다.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use ratatui::Frame;

use crate::tutorial::{level_label, region_label, snippet, steps, track, tryit, Region, Step, TRACKED_ID};

/// 이 폭보다 넓으면 직접 해 보기 화면도 좌우로 나눈다. 좁으면 위아래로 쌓는다.
const WIDE: u16 = 150;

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
    let mut out = Vec::new();
    let mut current = String::new();
    for word in s.split(' ') {
        let candidate = if current.is_empty() { word.to_string() } else { format!("{} {}", current, word) };
        if width(&candidate) <= cols {
            current = candidate;
            continue;
        }
        if !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
        let mut pieces = hard_wrap(word, cols);
        current = pieces.pop().unwrap_or_default();
        out.extend(pieces);
    }
    out.push(current);
    out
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

/// 설명 칸의 줄들.
pub fn explain_rows(step: &Step, cols: usize) -> Vec<Line<'static>> {
    let mut rows = Vec::new();
    for text in &step.explain {
        rows.extend(labeled("• ", Color::Cyan, text, cols));
    }
    rows.extend(labeled("Python  ", Color::LightBlue, &step.python_note, cols));
    rows
}

pub fn track_rows(step: &Step, cols: usize) -> Vec<Line<'static>> {
    track(&step.number)
        .iter()
        .flat_map(|line| labeled("  ", Color::Gray, line, cols))
        .collect()
}

/// 코드 조각을 줄 번호와 함께. 긴 줄은 접어서 다음 줄에 이어 쓴다(줄 번호 칸은 비움).
pub fn code_rows(regions: &[Region], cols: usize) -> Vec<Line<'static>> {
    let gutter = regions
        .iter()
        .map(|r| (r.start + r.lines.len()).to_string().len())
        .max()
        .unwrap_or(1);
    let body = cols.saturating_sub(gutter + 3).max(8);
    let mut rows = Vec::new();
    for (k, r) in regions.iter().enumerate() {
        if k > 0 {
            let text = format!("{:>w$} ⋮ {}:{}", "", r.path, r.start, w = gutter);
            rows.extend(hard_wrap(&text, cols).into_iter().map(|t| Line::styled(t, dim())));
        }
        for (j, line) in r.lines.iter().enumerate() {
            for (m, piece) in hard_wrap(line, body).into_iter().enumerate() {
                let number = if m == 0 { format!("{:>w$}", r.start + j, w = gutter) } else { " ".repeat(gutter) };
                rows.push(Line::from(vec![
                    Span::styled(number, dim()),
                    Span::styled(" │ ", dim()),
                    Span::raw(piece),
                ]));
            }
        }
    }
    rows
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
        rows.extend(hard_wrap(line, cols).into_iter().map(|t| Line::styled(t, style)));
    }
    rows
}

/// Python 쪽: 실수한 줄과 실제 실행 출력. 돌려주는 값: (머리 줄들, 출력 줄들). 넘치면 출력의 끝을 남긴다.
pub fn python_try_rows(number: &str, cols: usize) -> (Vec<Line<'static>>, Vec<Line<'static>>) {
    let Some((_, mistakes, output)) = tryit(number) else { return (Vec::new(), Vec::new()) };
    let mut head = vec![Line::styled(format!("실수한 줄 (concepts/tryit/{}.py):", number), dim())];
    for m in mistakes {
        head.extend(hard_wrap(m, cols).into_iter().map(|t| Line::styled(t, Style::new().fg(Color::Yellow))));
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
        out.extend(hard_wrap(line, cols).into_iter().map(|t| Line::styled(t, style)));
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

/// 튜토리얼 화면(제목 줄과 키 안내 줄 사이). step 0은 목차.
pub fn draw(frame: &mut Frame, area: Rect, step: usize, show_try: bool) {
    let all = steps();
    if step == 0 || step > all.len() {
        draw_contents(frame, area);
        return;
    }
    let s = &all[step - 1];
    let inner = area.width.saturating_sub(2) as usize;
    let explain = explain_rows(s, inner);
    let tracked = track_rows(s, inner);
    let explain_h = explain.len() as u16 + 2;
    let track_h = if show_try { 0 } else { tracked.len() as u16 + 2 };
    let [top, middle, body] = Layout::vertical([
        Constraint::Length(explain_h),
        Constraint::Length(track_h),
        Constraint::Min(6),
    ])
    .areas(area);

    let title = format!(" {}/{} {} · {} ", s.number, all.len(), s.title, level_label(&s.level));
    frame.render_widget(
        Paragraph::new(explain).block(pane(title, Color::Cyan)),
        top,
    );
    if !show_try {
        let title = format!(" 청구 한 건 따라가기: {} (실손, 185,300원) · Rust에서 실제로 나온 값 ", TRACKED_ID);
        let short = format!(" 따라가기: {} · Rust 실제 값 ", TRACKED_ID);
        let title = fit_title(title, short, middle.width as usize);
        frame.render_widget(Paragraph::new(tracked).block(pane(title, Color::Green)), middle);
        draw_code(frame, body, s);
    } else {
        draw_try(frame, body, s);
    }
}

fn draw_code(frame: &mut Frame, area: Rect, s: &Step) {
    let [left, right] = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);
    for (rect, rust) in [(left, true), (right, false)] {
        let regions = snippet(&s.number, rust);
        let cols = rect.width.saturating_sub(2) as usize;
        let rows = keep_head(code_rows(&regions, cols), rect.height.saturating_sub(2) as usize, "소스에서 보세요");
        let (name, color) = if rust { ("Rust", Color::LightRed) } else { ("Python", Color::LightBlue) };
        let title = fit_title(
            format!(" {} {} ", name, region_label(&regions)),
            format!(" {} {} ", name, short_label(&regions)),
            rect.width as usize,
        );
        frame.render_widget(Paragraph::new(rows).block(pane(title, color)), rect);
    }
}

/// 직접 해 보기: Rust 컴파일 오류(저장한 실제 출력)와 Python 실행 결과(저장한 실제 출력).
pub fn try_layout(area: Rect, s: &Step) -> (Rect, Rect) {
    if area.width >= WIDE {
        let [l, r] = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(area);
        return (l, r);
    }
    let cols = area.width.saturating_sub(2) as usize;
    let rust_need = rust_try_rows(&s.number, cols).len() as u16 + 2;
    let (head, out) = python_try_rows(&s.number, cols);
    let py_need = (head.len() + out.len()) as u16 + 2;
    let rust_h = if rust_need + py_need <= area.height {
        rust_need
    } else {
        area.height.saturating_sub(py_need.min(area.height / 3).max(8))
    };
    let [top, bottom] = Layout::vertical([Constraint::Length(rust_h), Constraint::Min(4)]).areas(area);
    (top, bottom)
}

fn draw_try(frame: &mut Frame, area: Rect, s: &Step) {
    let (rust_area, py_area) = try_layout(area, s);
    let cols = rust_area.width.saturating_sub(2) as usize;
    let more = format!("concepts/tryit/{}-rust.txt", s.number);
    let rows = keep_head(rust_try_rows(&s.number, cols), rust_area.height.saturating_sub(2) as usize, &more);
    let title = fit_title(
        String::from(" Rust: 이 개념을 어기면 · cargo check 실제 출력 (미리 실행해 저장) "),
        String::from(" Rust: cargo check 실제 출력 "),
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
        String::from(" Python: 같은 실수를 실제로 실행한 결과 (저장) "),
        String::from(" Python: 실행 결과 "),
        py_area.width as usize,
    );
    frame.render_widget(Paragraph::new(rows).block(pane(title, Color::LightBlue)), py_area);
}

/// 0단계: 목차.
pub fn contents_rows(cols: usize) -> Vec<Line<'static>> {
    let mut rows = Vec::new();
    let intro = [
        "청구 처리기 코드에 실제로 쓰인 Rust 개념을 한 단계에 하나씩 짚습니다. 속도 비교는 대시보드와 측정 화면(b)에서 봅니다.",
        "단계마다: 설명, 청구 한 건 따라가기, Rust 코드와 Python 코드 나란히 보기, x로 직접 해 보기(이 개념을 어기면 생기는 일).",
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
            "배운것" => Color::Green,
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
        "Enter나 →: 1단계부터. 숫자: 그 단계로 바로 (10~14는 두 숫자를 1초 안에). t나 Esc: 대시보드로.",
        cols,
    ));
    rows
}

fn draw_contents(frame: &mut Frame, area: Rect) {
    let cols = area.width.saturating_sub(2) as usize;
    let block = pane(String::from(" Rust 개념 튜토리얼: 목차 "), Color::Cyan);
    frame.render_widget(Paragraph::new(contents_rows(cols)).block(block), area);
}
