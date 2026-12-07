//! 터미널 대시보드(run)와 튜토리얼 모드(tutorial). (06장)
//!
//! 화면을 그리는 스레드(이 파일의 반복문)와 일하는 스레드(run_parallel)는 따로 돈다.
//! 둘은 `Arc<Progress>`로 진행 상황을 나눠 본다. Arc는 "여러 스레드가 함께 가지는 소유권"이다.

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Gauge, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use crate::comma;
use crate::guide::{Guide, INTRO, OUTRO, STEPS};
use crate::model::Verdict;
use crate::parallel::{run_parallel, ParallelResult, Progress};
use crate::parse::{data_lines, parse_line, ParseError};

/// 일하는 스레드가 돌려주는 값: 결과와 처리에 걸린 초.
type JobOutput = Result<(ParallelResult, f64), String>;

/// 뒤에서 도는 처리 작업 하나.
struct Job {
    progress: Arc<Progress>,
    started: Instant,
    handle: Option<JoinHandle<JobOutput>>,
    output: Option<JobOutput>,
    finished_after: Option<f64>,
}

impl Job {
    /// 새 스레드에서 파일을 읽고(text가 None이면) 병렬 처리를 시작한다.
    fn spawn(path: String, text: Option<Arc<String>>, threads: usize) -> Job {
        let progress = Arc::new(Progress::new(threads));
        let shared = Arc::clone(&progress); // 같은 Progress를 가리키는 소유권 하나 더
        let handle = thread::spawn(move || {
            let text = match text {
                Some(t) => t,
                None => Arc::new(std::fs::read_to_string(&path).map_err(|e| format!("{}: {}", path, e))?),
            };
            let lines = data_lines(&text);
            let t0 = Instant::now();
            let result = run_parallel(&lines, threads, &shared);
            Ok((result, t0.elapsed().as_secs_f64()))
        });
        Job { progress, started: Instant::now(), handle: Some(handle), output: None, finished_after: None }
    }

    /// 끝났으면 결과를 거둬들인다. 그리는 반복문이 매번 부른다.
    fn poll(&mut self) {
        if self.handle.as_ref().is_some_and(|h| h.is_finished()) {
            let handle = self.handle.take().expect("위에서 확인함");
            let output = handle.join().unwrap_or_else(|_| Err(String::from("작업 스레드가 비정상 종료함")));
            self.output = Some(output);
            self.finished_after = Some(self.started.elapsed().as_secs_f64());
        }
    }

    fn is_done(&self) -> bool {
        self.output.is_some()
    }

    fn elapsed(&self) -> f64 {
        self.finished_after.unwrap_or_else(|| self.started.elapsed().as_secs_f64())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Run,
    Tutorial,
}

struct App {
    mode: Mode,
    path: String,
    threads: usize,
    /// 튜토리얼 단계. 0 = 시작 화면, 1..=5 = 단계, 6 = 끝.
    step: usize,
    text: Option<Arc<String>>,
    job: Option<Job>,
    work_title: String,
    work_lines: Vec<String>,
    quit: bool,
}

pub fn run_dashboard(path: &str, threads: usize) -> std::io::Result<()> {
    let mut app = App::new(Mode::Run, path, threads);
    app.job = Some(Job::spawn(app.path.clone(), None, threads));
    app.work_title = String::from("최근 오류");
    run_app(app)
}

pub fn run_tutorial(path: &str, threads: usize) -> std::io::Result<()> {
    run_app(App::new(Mode::Tutorial, path, threads))
}

fn run_app(mut app: App) -> std::io::Result<()> {
    let mut terminal = ratatui::init(); // 원시 모드 + 대체 화면. 패닉이 나도 터미널을 되돌린다.
    let outcome = event_loop(&mut terminal, &mut app);
    ratatui::restore();
    outcome
}

fn event_loop(terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
    while !app.quit {
        if let Some(job) = app.job.as_mut() {
            job.poll();
        }
        terminal.draw(|frame| app.draw(frame))?;
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    let ctrl_c = key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);
                    app.on_key(key.code, ctrl_c);
                }
            }
        }
    }
    Ok(())
}

impl App {
    fn new(mode: Mode, path: &str, threads: usize) -> App {
        App {
            mode,
            path: path.to_string(),
            threads,
            step: 0,
            text: None,
            job: None,
            work_title: String::from("작업 내용"),
            work_lines: Vec::new(),
            quit: false,
        }
    }

    fn on_key(&mut self, code: KeyCode, ctrl_c: bool) {
        if ctrl_c || matches!(code, KeyCode::Char('q') | KeyCode::Esc) {
            self.quit = true;
            return;
        }
        let job_done = self.job.as_ref().is_none_or(|j| j.is_done());
        match self.mode {
            Mode::Run => {
                if code == KeyCode::Char('r') && job_done {
                    self.job = Some(Job::spawn(self.path.clone(), None, self.threads));
                }
            }
            Mode::Tutorial => {
                let next = matches!(code, KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Right);
                if next && job_done && self.step < 6 {
                    self.step += 1;
                    self.enter_step();
                }
            }
        }
    }

    /// 튜토리얼 단계에 들어갈 때 그 단계의 기능을 실제로 실행한다.
    fn enter_step(&mut self) {
        match self.step {
            1 => self.step_read(),
            2 => self.step_transitions(),
            3 => self.step_errors(),
            4 => {
                self.work_title = String::from("최근 오류 (처리 중에 들어오는 대로)");
                self.work_lines.clear();
                self.job = Some(Job::spawn(self.path.clone(), self.text.clone(), self.threads));
            }
            5 => self.step_summary(),
            _ => {
                self.work_title = String::from("끝");
                self.work_lines = vec![String::from("q를 누르면 끝납니다.")];
            }
        }
    }

    fn step_read(&mut self) {
        self.work_title = String::from("1. 데이터 읽기: 결과");
        let t0 = Instant::now();
        match std::fs::read_to_string(&self.path) {
            Ok(text) => {
                let secs = t0.elapsed().as_secs_f64();
                let lines = data_lines(&text);
                self.work_lines = vec![
                    format!("파일: {} ({} 바이트)", self.path, comma(text.len() as u64)),
                    format!("데이터 줄: {}개 (머리줄 제외), 읽고 나누는 데 {:.3}초", comma(lines.len() as u64), secs),
                    String::from("앞쪽 세 줄:"),
                ];
                for line in lines.iter().take(3) {
                    self.work_lines.push(format!("  {}", line));
                }
                self.text = Some(Arc::new(text)); // 이후 단계가 함께 쓰도록 Arc로 감싼다
            }
            Err(e) => {
                self.work_lines = vec![format!("읽기 실패: {}", e), String::from("q로 끝내고 경로를 확인하세요.")];
            }
        }
    }

    fn step_transitions(&mut self) {
        self.work_title = String::from("2. 상태 전이: 앞쪽 청구 몇 건");
        self.work_lines.clear();
        let Some(text) = self.text.clone() else { return };
        let (mut paid, mut rejected, mut review) = (0, 0, 0);
        for line in data_lines(&text) {
            let Ok(claim) = parse_line(line) else { continue };
            // review(self)가 claim을 가져가므로, 보여 줄 정보는 먼저 꺼내 둔다.
            let label = format!(
                "{} {} {}원 서류 {}",
                claim.id,
                claim.product.label(),
                comma(claim.amount),
                claim.docs.label()
            );
            let (want, outcome) = match claim.review() {
                Verdict::Approve(approved) => {
                    let payment = approved.pay();
                    paid += 1;
                    (paid <= 3, format!("지급 (영수증 {}원)", comma(payment.amount)))
                }
                Verdict::Reject(_) => {
                    rejected += 1;
                    (rejected <= 2, String::from("반려 (서류 누락)"))
                }
                Verdict::Escalate(_) => {
                    review += 1;
                    (review <= 2, String::from("정밀 심사 (기준 금액 초과)"))
                }
            };
            if want {
                self.work_lines.push(format!("{}  -> 심사 -> {}", label, outcome));
            }
            if paid >= 3 && rejected >= 2 && review >= 2 {
                break;
            }
        }
    }

    fn step_errors(&mut self) {
        self.work_title = String::from("3. 오류 처리: 깨진 줄");
        self.work_lines.clear();
        let Some(text) = self.text.clone() else { return };
        let lines = data_lines(&text);
        let mut kinds = [0u64; ParseError::KINDS];
        let mut first = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            if let Err(e) = parse_line(line) {
                kinds[e.kind()] += 1;
                if first.len() < 5 {
                    first.push(format!("  {}번 줄: {}", i + 2, e.message()));
                }
            }
        }
        let total: u64 = kinds.iter().sum();
        self.work_lines.push(format!("깨진 줄 {}개 / 전체 {}줄", comma(total), comma(lines.len() as u64)));
        let by_kind: Vec<String> = kinds
            .iter()
            .enumerate()
            .map(|(k, n)| format!("{} {}", ParseError::kind_name(k), comma(*n)))
            .collect();
        self.work_lines.push(format!("종류별: {}", by_kind.join(", ")));
        self.work_lines.push(String::from("처음 다섯 개:"));
        self.work_lines.extend(first);
    }

    fn step_summary(&mut self) {
        self.work_title = String::from("5. 집계: 최종 결과");
        self.work_lines.clear();
        let Some(Some(Ok((result, _)))) = self.job.as_ref().map(|j| j.output.as_ref()) else {
            self.work_lines.push(String::from("4단계 결과가 없습니다."));
            return;
        };
        let t = &result.tally;
        let parts: Vec<String> = result.per_thread.iter().map(|n| comma(*n)).collect();
        self.work_lines = vec![
            format!("스레드별 줄 수: {} -> 합계 {}", parts.join(" + "), comma(t.lines)),
            format!(
                "지급 {} + 반려 {} + 정밀 심사 {} + 오류 {} = {}",
                comma(t.paid),
                comma(t.rejected),
                comma(t.review),
                comma(t.error_total()),
                comma(t.accounted())
            ),
            format!("합계 확인: {}", if t.accounted() == t.lines { "맞음" } else { "안 맞음!" }),
            format!("지급 총액: {}원", comma(t.paid_total)),
            t.result_line(),
        ];
    }

    fn guide(&self) -> &'static Guide {
        match self.mode {
            Mode::Tutorial => match self.step {
                0 => &INTRO,
                1..=5 => &STEPS[self.step - 1],
                _ => &OUTRO,
            },
            Mode::Run => match &self.job {
                Some(job) if job.is_done() => &STEPS[4],
                Some(job) if job.progress.total_lines.load(Ordering::Relaxed) > 0 => &STEPS[3],
                _ => &STEPS[0],
            },
        }
    }

    fn draw(&self, frame: &mut Frame) {
        let [title, gauge, middle, work, guide, help] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(8),
            Constraint::Min(4),
            Constraint::Length(7),
            Constraint::Length(1),
        ])
        .areas(frame.area());
        let [counts, threads] =
            Layout::horizontal([Constraint::Percentage(42), Constraint::Percentage(58)]).areas(middle);

        self.draw_title(frame, title);
        self.draw_gauge(frame, gauge);
        self.draw_counts(frame, counts);
        self.draw_threads(frame, threads);
        self.draw_work(frame, work);
        self.draw_guide(frame, guide);
        self.draw_help(frame, help);
    }

    fn draw_title(&self, frame: &mut Frame, area: Rect) {
        let mut text = format!(" Rust 청구 처리기 | {} | 스레드 {}", self.path, self.threads);
        if self.mode == Mode::Tutorial {
            let step = match self.step {
                0 => String::from("시작"),
                1..=5 => format!("단계 {}/5 {}", self.step, STEPS[self.step - 1].title),
                _ => String::from("끝"),
            };
            text.push_str(&format!(" | 튜토리얼 {}", step));
        }
        let style = Style::new().fg(Color::Black).bg(Color::Cyan).add_modifier(Modifier::BOLD);
        frame.render_widget(Paragraph::new(text).style(style), area);
    }

    fn draw_gauge(&self, frame: &mut Frame, area: Rect) {
        let (ratio, label) = match &self.job {
            None => (0.0, String::from("아직 시작 전")),
            Some(job) => {
                let total = job.progress.total_lines.load(Ordering::Relaxed);
                let done = job.progress.done();
                let secs = job.elapsed();
                let rate = if secs > 0.0 { done as f64 / secs } else { 0.0 };
                let ratio = if total > 0 { done as f64 / total as f64 } else { 0.0 };
                let state = match &job.output {
                    None if total == 0 => String::from("파일 읽는 중"),
                    None => String::from("처리 중"),
                    Some(Ok(_)) => String::from("완료"),
                    Some(Err(e)) => format!("실패: {}", e),
                };
                let label = format!(
                    "{} {}/{}줄  초당 {}건  경과 {:.2}초",
                    state,
                    comma(done),
                    comma(total),
                    comma(rate as u64),
                    secs
                );
                (ratio.clamp(0.0, 1.0), label)
            }
        };
        let gauge = Gauge::default()
            .block(Block::bordered().title(" 진행 "))
            .gauge_style(Style::new().fg(Color::Green).bg(Color::DarkGray))
            .ratio(ratio)
            .label(label);
        frame.render_widget(gauge, area);
    }

    fn draw_counts(&self, frame: &mut Frame, area: Rect) {
        let p = self.job.as_ref().map(|j| &j.progress);
        let get = |f: fn(&Progress) -> u64| p.map(|p| f(p)).unwrap_or(0);
        let rows = [
            ("지급", get(|p| p.paid.load(Ordering::Relaxed)), "건", Color::Green),
            ("반려", get(|p| p.rejected.load(Ordering::Relaxed)), "건", Color::Yellow),
            ("정밀 심사", get(|p| p.review.load(Ordering::Relaxed)), "건", Color::Magenta),
            ("오류", get(|p| p.errors.load(Ordering::Relaxed)), "건", Color::Red),
            ("지급 총액", get(|p| p.paid_total.load(Ordering::Relaxed)), "원", Color::Cyan),
        ];
        let lines: Vec<Line> = rows
            .iter()
            .map(|(label, n, unit, color)| {
                let pad = 10usize.saturating_sub(Span::raw(*label).width());
                Line::from(vec![
                    Span::styled(format!("{}{}", label, " ".repeat(pad)), Style::new().fg(*color)),
                    Span::raw(format!("{:>18}{}", comma(*n), unit)),
                ])
            })
            .collect();
        frame.render_widget(Paragraph::new(lines).block(Block::bordered().title(" 상태별 건수 ")), area);
    }

    fn draw_threads(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(" 스레드별 처리량 ");
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let Some(job) = &self.job else { return };
        let total = job.progress.total_lines.load(Ordering::Relaxed);
        let n = job.progress.per_thread.len() as u64;
        let expected = total.div_ceil(n.max(1)).max(1);
        let bar_width = (inner.width as usize).saturating_sub(16).max(4);
        let rows = inner.height as usize;
        let mut lines = Vec::new();
        for (i, count) in job.progress.per_thread.iter().enumerate().take(rows) {
            let done = count.load(Ordering::Relaxed);
            let filled = ((done as f64 / expected as f64) * bar_width as f64).round() as usize;
            let filled = filled.min(bar_width);
            lines.push(Line::from(vec![
                Span::raw(format!("#{:<2} ", i + 1)),
                Span::styled("█".repeat(filled), Style::new().fg(Color::Green)),
                Span::styled("░".repeat(bar_width - filled), Style::new().fg(Color::DarkGray)),
                Span::raw(format!(" {:>9}", comma(done))),
            ]));
        }
        if job.progress.per_thread.len() > rows {
            if let Some(last) = lines.last_mut() {
                *last = Line::from(format!("... 외 {}개 스레드", job.progress.per_thread.len() - rows + 1));
            }
        }
        frame.render_widget(Paragraph::new(lines), inner);
    }

    fn draw_work(&self, frame: &mut Frame, area: Rect) {
        // 처리 중이거나 run 모드면 공유 목록(Mutex)에서 최근 오류를 읽어 온다.
        let showing_job = self.mode == Mode::Run || self.step == 4;
        let lines: Vec<Line> = match (&self.job, showing_job) {
            (Some(job), true) => {
                let recent = job.progress.recent.lock().expect("잠금이 오염됨");
                recent.iter().map(|s| Line::from(s.clone())).collect()
            }
            _ => self.work_lines.iter().map(|s| Line::from(s.clone())).collect(),
        };
        let block = Block::bordered().title(format!(" {} ", self.work_title));
        frame.render_widget(Paragraph::new(lines).block(block), area);
    }

    fn draw_guide(&self, frame: &mut Frame, area: Rect) {
        let g = self.guide();
        let label = |text: &'static str, color: Color| {
            Span::styled(text, Style::new().fg(color).add_modifier(Modifier::BOLD))
        };
        let lines = vec![
            Line::from(vec![label("지금    ", Color::Cyan), Span::raw(g.now)]),
            Line::from(vec![label("Rust    ", Color::LightRed), Span::raw(g.rust)]),
            Line::from(vec![label("Python  ", Color::LightBlue), Span::raw(g.python)]),
        ];
        let block = Block::bordered()
            .title(format!(" 안내: {} ", g.title))
            .border_style(Style::new().fg(Color::Cyan));
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).block(block), area);
    }

    fn draw_help(&self, frame: &mut Frame, area: Rect) {
        let job_done = self.job.as_ref().is_none_or(|j| j.is_done());
        let text = match self.mode {
            Mode::Run if job_done => " r 다시 실행   q 종료",
            Mode::Run => " 처리 중...   q 종료",
            Mode::Tutorial if self.step >= 6 => " q 종료",
            Mode::Tutorial if job_done => " Enter 다음 단계   q 종료",
            Mode::Tutorial => " 처리가 끝나면 Enter로 넘어갑니다   q 종료",
        };
        frame.render_widget(Paragraph::new(text).style(Style::new().fg(Color::Gray)), area);
    }
}
