//! 터미널 대시보드(run)와 튜토리얼 모드(tutorial). (06장)
//!
//! 화면을 그리는 스레드(이 파일의 반복문)와 일하는 스레드(run_parallel)는 따로 돈다.
//! 둘은 `Arc<Progress>`로 진행 상황을 나눠 본다. Arc는 "여러 스레드가 함께 가지는 소유권"이다.

use std::cell::Cell;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Gauge, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use crate::bacon::{is_running, read_status, CompilerStatus};
use crate::bench_runner::{self, MeasureState, Method};
use crate::comma;
use crate::guide::{Guide, INTRO, MEASURE, MEASURE_FALLBACK, OUTRO, STEPS};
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

/// 화면(TUI) 설정. main.rs가 명령줄에서 채운다.
pub struct TuiOptions {
    pub path: String,
    pub threads: usize,
    /// hyperfine 결과(JSON, 로그)를 둘 폴더
    pub measure_out: PathBuf,
    /// bacon이 내보내는 위치 파일
    pub bacon_file: PathBuf,
    /// Python 판 진입점 (측정할 때 씀)
    pub python_app: PathBuf,
}

/// 지금 보고 있는 화면. Tab으로 바꾼다.
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Dashboard,
    Measure,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Run,
    Tutorial,
}

struct App {
    mode: Mode,
    view: View,
    path: String,
    threads: usize,
    measure_out: PathBuf,
    bacon_file: PathBuf,
    python_app: PathBuf,
    measure: Option<Arc<Mutex<MeasureState>>>,
    /// bacon이 떠 있는지 마지막으로 확인한 시각과 결과 (1초에 한 번만 확인)
    bacon_alive: Cell<Option<(Instant, bool)>>,
    /// 튜토리얼 단계. 0 = 시작 화면, 1..=5 = 단계, 6 = 끝.
    step: usize,
    text: Option<Arc<String>>,
    job: Option<Job>,
    work_title: String,
    work_lines: Vec<String>,
    /// 대시보드에서 t로 튜토리얼에 들어갈 때 맡겨 둔 대시보드 작업. 돌아오면 되찾는다.
    saved_job: Option<Job>,
    quit: bool,
}

pub fn run_dashboard(opts: &TuiOptions) -> std::io::Result<()> {
    let mut app = App::new(Mode::Run, opts);
    let threads = opts.threads;
    app.job = Some(Job::spawn(app.path.clone(), None, threads));
    app.work_title = String::from("최근 오류");
    run_app(app)
}

pub fn run_tutorial(opts: &TuiOptions) -> std::io::Result<()> {
    run_app(App::new(Mode::Tutorial, opts))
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
    fn new(mode: Mode, opts: &TuiOptions) -> App {
        App {
            mode,
            view: View::Dashboard,
            path: opts.path.clone(),
            threads: opts.threads,
            measure_out: opts.measure_out.clone(),
            bacon_file: opts.bacon_file.clone(),
            python_app: opts.python_app.clone(),
            measure: None,
            bacon_alive: Cell::new(None),
            step: 0,
            text: None,
            job: None,
            work_title: String::from("작업 내용"),
            work_lines: Vec::new(),
            saved_job: None,
            quit: false,
        }
    }

    fn on_key(&mut self, code: KeyCode, ctrl_c: bool) {
        // q는 어디서나 끝내기. Esc는 튜토리얼 중이면 대시보드로, 아니면 끝내기.
        if ctrl_c || code == KeyCode::Char('q') {
            self.quit = true;
            return;
        }
        if code == KeyCode::Esc {
            match self.mode {
                Mode::Tutorial => self.leave_tutorial(),
                Mode::Run => self.quit = true,
            }
            return;
        }
        if code == KeyCode::Char('t') {
            match self.mode {
                Mode::Run => self.enter_tutorial(),
                Mode::Tutorial => self.leave_tutorial(),
            }
            return;
        }
        if code == KeyCode::Tab {
            self.view = match self.view {
                View::Dashboard => View::Measure,
                View::Measure => View::Dashboard,
            };
            return;
        }
        if code == KeyCode::Char('b') {
            self.view = View::Measure;
            if !self.measuring() {
                self.start_measure();
            }
            return;
        }
        if self.view == View::Measure {
            return; // 측정 화면에서는 b, Tab, q만 쓴다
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

    /// 대시보드에서 튜토리얼로. 대시보드 작업은 맡겨 두고 시작 화면(0단계)부터 연다.
    fn enter_tutorial(&mut self) {
        self.saved_job = self.job.take();
        self.mode = Mode::Tutorial;
        self.view = View::Dashboard;
        self.step = 0;
        self.text = None;
        self.work_title = String::from("작업 내용");
        self.work_lines.clear();
    }

    /// 튜토리얼에서 대시보드로. 맡겨 둔 작업을 되찾고, 없으면(tutorial 명령으로 시작한 경우) 새로 돌린다.
    fn leave_tutorial(&mut self) {
        self.job = self.saved_job.take();
        if self.job.is_none() {
            self.job = Some(Job::spawn(self.path.clone(), None, self.threads));
        }
        self.mode = Mode::Run;
        self.view = View::Dashboard;
        self.text = None;
        self.work_title = String::from("최근 오류");
        self.work_lines.clear();
    }

    fn measuring(&self) -> bool {
        self.measure.as_ref().is_some_and(|m| !m.lock().expect("잠금이 오염됨").finished)
    }

    /// 측정을 새로 시작한다. 이 프로그램 자신(current_exe)과 Python 판을 hyperfine으로 잰다.
    fn start_measure(&mut self) {
        let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("claims"));
        self.measure = Some(bench_runner::spawn(
            exe,
            self.python_app.clone(),
            self.path.clone(),
            self.measure_out.clone(),
        ));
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
                self.work_lines = vec![String::from("t나 Esc를 누르면 대시보드로 돌아갑니다. q를 누르면 끝납니다.")];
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
        if self.view == View::Measure {
            let fallback = self.measure.as_ref().is_some_and(|m| {
                m.lock().expect("잠금이 오염됨").method == Some(Method::SelfBench)
            });
            return if fallback { &MEASURE_FALLBACK } else { &MEASURE };
        }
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
        let [title, gauge, body, compiler, guide, help] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Min(12),
            Constraint::Length(5),
            Constraint::Length(7),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        self.draw_title(frame, title);
        match self.view {
            View::Dashboard => {
                let [middle, work] = Layout::vertical([Constraint::Length(8), Constraint::Min(4)]).areas(body);
                let [counts, threads] =
                    Layout::horizontal([Constraint::Percentage(42), Constraint::Percentage(58)]).areas(middle);
                self.draw_gauge(frame, gauge);
                self.draw_counts(frame, counts);
                self.draw_threads(frame, threads);
                self.draw_work(frame, work);
            }
            View::Measure => {
                self.draw_measure_gauge(frame, gauge);
                self.draw_measure(frame, body);
            }
        }
        self.draw_compiler(frame, compiler);
        self.draw_guide(frame, guide);
        self.draw_help(frame, help);
    }

    fn draw_measure_gauge(&self, frame: &mut Frame, area: Rect) {
        let (ratio, label) = match &self.measure {
            None => (0.0, String::from("b를 누르면 측정을 시작합니다")),
            Some(m) => {
                let s = m.lock().expect("잠금이 오염됨");
                let ratio = s.done_steps as f64 / s.total_steps.max(1) as f64;
                let label = if let Some(e) = &s.error {
                    format!("측정 실패: {}", e)
                } else if s.finished {
                    format!("측정 끝 {}/{}개 명령, 걸린 시간 {:.1}초", s.done_steps, s.total_steps, s.elapsed())
                } else {
                    format!(
                        "측정 중 {}/{}: {} 실행 중  경과 {:.1}초",
                        s.done_steps + 1,
                        s.total_steps,
                        s.current,
                        s.elapsed()
                    )
                };
                (ratio, label)
            }
        };
        let gauge = Gauge::default()
            .block(Block::bordered().title(" 측정 진행 "))
            .gauge_style(Style::new().fg(Color::Blue).bg(Color::DarkGray))
            .ratio(ratio.clamp(0.0, 1.0))
            .label(label);
        frame.render_widget(gauge, area);
    }

    /// 측정 결과: 명령마다 평균 막대와 흔들림 폭(평균 ± 표준편차), 그리고 "Rust가 몇 배".
    fn draw_measure(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(" 속도 측정 (b 다시 측정, Tab 대시보드) ");
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let Some(m) = &self.measure else {
            let lines = vec![
                Line::from("b를 누르면 두 구현 x 스레드 1/4/8 = 명령 6개를 잽니다."),
                Line::from(format!("hyperfine이 있으면 hyperfine --warmup {} --runs {}로, 없으면 자체 bench로 잽니다.", bench_runner::WARMUP, bench_runner::RUNS)),
                Line::from("Python 쪽이 오래 걸려 전체 30초 안팎이 걸립니다(이 컴퓨터 기준). 측정 중에는 파일을 고치지 마세요."),
            ];
            frame.render_widget(Paragraph::new(lines), inner);
            return;
        };
        let s = m.lock().expect("잠금이 오염됨").clone();
        let mut lines = Vec::new();
        let method = match &s.method {
            Some(Method::Hyperfine(v)) => format!(
                "방법: {} --warmup {} --runs {}  (프로세스 시작 + 파일 읽기 + 처리 전체 시간)",
                v,
                bench_runner::WARMUP,
                bench_runner::RUNS
            ),
            Some(Method::SelfBench) => format!(
                "방법: hyperfine 없음 -> 자체 bench로 대신 (1번 버리고 {}번, 파일 읽기 + 처리, 프로세스 시작 제외)",
                bench_runner::RUNS
            ),
            None => String::from("방법: 확인 중"),
        };
        lines.push(Line::from(Span::styled(method, Style::new().fg(Color::Cyan))));
        lines.push(Line::from(format!("입력: {}", self.path)));
        lines.push(Line::from(format!("결과 폴더: {}", s.out_dir.display())));
        lines.push(Line::from(""));

        let scale = s.rows.iter().map(|r| r.mean + r.stddev).fold(0.0, f64::max).max(1e-9);
        for r in &s.rows {
            // 막대 오른쪽 숫자. 폭이 모자라면 최소/최대를 뺀다.
            let label = format!("{:<6} 스레드 {} ", r.lang, r.threads);
            let long = format!(" {:>6.3}초 ±{:.3} (최소 {:.3}, 최대 {:.3})", r.mean, r.stddev, r.min, r.max);
            let short = format!(" {:>6.3}초 ±{:.3}", r.mean, r.stddev);
            let width = inner.width as usize;
            let fixed = |tail: &str| Span::raw(label.clone()).width() + Span::raw(tail.to_string()).width();
            let tail = if fixed(&long) + 20 <= width { long } else { short };
            let bar_width = width.saturating_sub(fixed(&tail)).max(5);
            let cells = |x: f64| ((x / scale) * bar_width as f64).round().max(0.0) as usize;
            let solid = cells(r.mean - r.stddev).max(1).min(bar_width);
            let spread = cells(r.mean + r.stddev).max(solid).min(bar_width) - solid;
            let color = if r.lang == "Rust" { Color::LightRed } else { Color::LightBlue };
            lines.push(Line::from(vec![
                Span::styled(label, Style::new().fg(color)),
                Span::styled("█".repeat(solid), Style::new().fg(color)),
                Span::styled("▒".repeat(spread), Style::new().fg(color)),
                Span::raw(" ".repeat(bar_width - solid - spread)),
                Span::raw(tail),
            ]));
        }
        for _ in s.rows.len()..s.total_steps {
            lines.push(Line::from(Span::styled("  (기다리는 중)", Style::new().fg(Color::DarkGray))));
        }
        lines.push(Line::from(Span::styled(
            "  █ = 평균 - 표준편차까지, ▒ = 평균 ± 표준편차(흔들림 폭)",
            Style::new().fg(Color::DarkGray),
        )));
        lines.push(Line::from(""));

        let mean_of = |lang: &str, n: usize| s.rows.iter().find(|r| r.lang == lang && r.threads == n).map(|r| r.mean);
        let mut ratios = Vec::new();
        for n in bench_runner::THREADS {
            if let (Some(rs), Some(py)) = (mean_of("Rust", n), mean_of("Python", n)) {
                ratios.push(format!("스레드 {}: Rust가 {:.1}배 빠름", n, py / rs));
            }
        }
        if !ratios.is_empty() {
            lines.push(Line::from(Span::styled(
                ratios.join("   "),
                Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            )));
        }
        let mut scaling = Vec::new();
        for lang in ["Rust", "Python"] {
            if let (Some(one), Some(eight)) = (mean_of(lang, 1), mean_of(lang, 8)) {
                scaling.push(format!("{} 스레드 1 -> 8: {:.2}배", lang, one / eight));
            }
        }
        if !scaling.is_empty() {
            lines.push(Line::from(scaling.join("   ")));
        }
        if let Some(e) = &s.error {
            lines.push(Line::from(Span::styled(format!("오류: {}", e), Style::new().fg(Color::Red))));
        }
        frame.render_widget(Paragraph::new(lines), inner);
    }

    /// bacon이 내보낸 .bacon-locations를 읽어 컴파일러 상태를 보여 준다.
    fn bacon_running(&self) -> bool {
        match self.bacon_alive.get() {
            Some((at, alive)) if at.elapsed().as_secs_f64() < 1.0 => alive,
            _ => {
                let alive = is_running(&self.bacon_file);
                self.bacon_alive.set(Some((Instant::now(), alive)));
                alive
            }
        }
    }

    fn draw_compiler(&self, frame: &mut Frame, area: Rect) {
        let mut lines = Vec::new();
        let running = self.bacon_running();
        let border = match read_status(&self.bacon_file) {
            CompilerStatus::Missing => {
                lines.push(Line::from(format!(
                    "bacon 꺼짐: {} 파일이 없습니다. sh demo/start.sh로 띄우면 여기에 컴파일 결과가 나옵니다.",
                    self.bacon_file.display()
                )));
                Color::DarkGray
            }
            CompilerStatus::Checked { age, diags } => {
                let errors = diags.iter().filter(|d| d.kind == "error").count();
                let warnings = diags.len() - errors;
                let when = if running {
                    format!("{}초 전 검사", age.as_secs())
                } else {
                    format!("bacon 꺼짐, {}초 전 마지막 검사 결과", age.as_secs())
                };
                if diags.is_empty() {
                    lines.push(Line::from(Span::styled(
                        format!("에러 0개, 경고 0개 ({}). 컴파일 통과.", when),
                        Style::new().fg(Color::Green).add_modifier(Modifier::BOLD),
                    )));
                } else {
                    let color = if errors > 0 { Color::Red } else { Color::Yellow };
                    lines.push(Line::from(Span::styled(
                        format!("에러 {}개, 경고 {}개 ({})", errors, warnings, when),
                        Style::new().fg(color).add_modifier(Modifier::BOLD),
                    )));
                    let room = (area.height as usize).saturating_sub(3);
                    for d in diags.iter().take(room) {
                        lines.push(Line::from(format!(
                            "{} {} {}:{}:{} {}",
                            d.kind,
                            d.code.as_deref().unwrap_or("-"),
                            d.path,
                            d.line,
                            d.column,
                            d.message
                        )));
                    }
                    if diags.len() > room {
                        lines.push(Line::from(format!("... 외 {}개", diags.len() - room)));
                    }
                }
                if errors > 0 { Color::Red } else { Color::Green }
            }
        };
        let block = Block::bordered()
            .title(" 컴파일러 상태 (bacon) ")
            .border_style(Style::new().fg(border));
        frame.render_widget(Paragraph::new(lines).block(block), area);
    }

    fn draw_title(&self, frame: &mut Frame, area: Rect) {
        // 지금 화면 이름을 경로보다 앞에 둔다. 경로가 길면 오른쪽이 잘리기 때문이다.
        let view = match (self.view, self.mode) {
            (View::Measure, _) => String::from("속도 측정"),
            (View::Dashboard, Mode::Run) => String::from("대시보드"),
            (View::Dashboard, Mode::Tutorial) => match self.step {
                0 => String::from("튜토리얼 시작"),
                1..=5 => format!("튜토리얼 {}/5 {}", self.step, STEPS[self.step - 1].title),
                _ => String::from("튜토리얼 끝"),
            },
        };
        let text = format!(" Rust 청구 처리기 [{}] | {} | 스레드 {}", view, self.path, self.threads);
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

    /// 지금 화면에서 쓸 수 있는 키 목록 (키, 긴 설명, 짧은 설명).
    fn menu_items(&self) -> Vec<(&'static str, &'static str, &'static str)> {
        let job_done = self.job.as_ref().is_none_or(|j| j.is_done());
        let mut items = Vec::new();
        match (self.view, self.mode) {
            (View::Measure, _) => {
                if !self.measuring() {
                    items.push(("b", "측정 시작", "측정"));
                }
                items.push(("Tab", "대시보드로", "대시보드"));
            }
            (View::Dashboard, Mode::Run) => {
                if job_done {
                    items.push(("r", "다시 실행", "다시"));
                }
                items.push(("b", "속도 측정", "측정"));
                items.push(("Tab", "화면 전환", "전환"));
            }
            (View::Dashboard, Mode::Tutorial) => {
                if job_done && self.step < 6 {
                    items.push(("Enter", "다음 단계", "다음"));
                }
                items.push(("b", "속도 측정", "측정"));
                items.push(("Tab", "화면 전환", "전환"));
            }
        }
        match self.mode {
            Mode::Run => {
                items.push(("t", "튜토리얼", "튜토리얼"));
                items.push(("q/Esc", "끝내기", "끝"));
            }
            Mode::Tutorial => {
                items.push(("t/Esc", "대시보드로", "대시보드"));
                items.push(("q", "끝내기", "끝"));
            }
        }
        items
    }

    /// 아래쪽 키 안내 줄(메뉴). 폭이 모자라면 짧은 설명으로 바꾼다.
    fn draw_help(&self, frame: &mut Frame, area: Rect) {
        let items = self.menu_items();
        let busy = if self.measuring() {
            Some("측정 중... ")
        } else if !self.job.as_ref().is_none_or(|j| j.is_done()) {
            Some("처리 중... ")
        } else {
            None
        };
        let build = |short: bool| {
            let mut spans = vec![Span::raw(" ")];
            if let Some(text) = busy {
                spans.push(Span::styled(text, Style::new().fg(Color::Yellow)));
            }
            for (i, (key, long, brief)) in items.iter().enumerate() {
                if i > 0 {
                    spans.push(Span::styled(" | ", Style::new().fg(Color::DarkGray)));
                }
                spans.push(Span::styled(*key, Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
                spans.push(Span::styled(format!(" {}", if short { brief } else { long }), Style::new().fg(Color::Gray)));
            }
            Line::from(spans)
        };
        let full = build(false);
        let line = if full.width() <= area.width as usize { full } else { build(true) };
        frame.render_widget(Paragraph::new(line), area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(mode: Mode) -> App {
        let opts = TuiOptions {
            path: String::from("/없는/파일.csv"),
            threads: 2,
            measure_out: PathBuf::from("/tmp/claims-measure-test"),
            bacon_file: PathBuf::from("/없는/.bacon-locations"),
            python_app: PathBuf::from("python/app.py"),
        };
        App::new(mode, &opts)
    }

    fn menu_width(a: &App, short: bool) -> usize {
        a.menu_items()
            .iter()
            .map(|(k, long, brief)| Span::raw(format!(" | {} {}", k, if short { brief } else { long })).width())
            .sum::<usize>()
            + 12 // 앞 공백과 "처리 중... "
    }

    #[test]
    fn t_and_esc_switch_between_dashboard_and_tutorial() {
        let mut a = app(Mode::Run);
        a.on_key(KeyCode::Char('t'), false);
        assert!(a.mode == Mode::Tutorial && a.step == 0 && !a.quit);
        a.on_key(KeyCode::Esc, false); // 튜토리얼 중 Esc: 끝내지 않고 대시보드로
        assert!(a.mode == Mode::Run && !a.quit);
        a.on_key(KeyCode::Char('t'), false);
        a.on_key(KeyCode::Char('t'), false); // t로도 돌아온다
        assert!(a.mode == Mode::Run && !a.quit);
        a.on_key(KeyCode::Esc, false); // 대시보드에서 Esc: 끝내기 (예전과 같음)
        assert!(a.quit);

        let mut a = app(Mode::Tutorial); // tutorial 명령으로 시작한 경우
        a.on_key(KeyCode::Char('q'), false);
        assert!(a.quit);
    }

    #[test]
    fn menu_fits_in_95_columns() {
        // 발표 화면 왼쪽 칸이 95칸이다. 긴 설명이 넘치면 짧은 설명을 쓰는데, 둘 중 하나는 들어가야 한다.
        for mode in [Mode::Run, Mode::Tutorial] {
            for view in [View::Dashboard, View::Measure] {
                let mut a = app(mode);
                a.view = view;
                assert!(menu_width(&a, false) <= 95 || menu_width(&a, true) <= 95);
            }
        }
        let a = app(Mode::Run);
        assert!(menu_width(&a, false) <= 95, "대시보드 메뉴는 긴 설명으로 들어가야 함");
    }
}
