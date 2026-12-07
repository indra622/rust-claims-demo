//! 터미널 대시보드(run)와 튜토리얼(t 키, 또는 tutorial 명령).
//! 튜토리얼 화면은 tutorial_view.rs가 그리고, 내용은 tutorial.rs와 concepts/steps.txt에 있다.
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
use crate::guide::{Guide, DASH_DONE, DASH_READING, DASH_RUNNING, INTRO, MEASURE, MEASURE_FALLBACK};
use crate::parallel::{run_parallel, ParallelResult, Progress};
use crate::parse::data_lines;
use crate::tutorial::{steps, tryit};
use crate::tutorial_view;
use crate::viewer::Viewer;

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
    /// 새 스레드에서 파일을 읽고 병렬 처리를 시작한다.
    fn spawn(path: String, threads: usize) -> Job {
        let progress = Arc::new(Progress::new(threads));
        let shared = Arc::clone(&progress); // 같은 Progress를 가리키는 소유권 하나 더
        let handle = thread::spawn(move || {
            // [튜토리얼 08 시작]
            let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {}", path, e))?;
            let lines = data_lines(&text); // lines는 text를 빌린다: text보다 오래 쓸 수 없다
            let t0 = Instant::now();
            let result = run_parallel(&lines, threads, &shared);
            Ok((result, t0.elapsed().as_secs_f64()))
            // [튜토리얼 08 끝]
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

/// 지금 보고 있는 화면. Tab으로 대시보드와 측정을 바꾸고, v로 데이터 보기에 들어간다.
#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Dashboard,
    Measure,
    Data,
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
    /// 튜토리얼 단계. 0 = 목차, 1..=14 = 개념 단계.
    step: usize,
    /// x를 눌러 "직접 해 보기"를 보고 있는지
    show_try: bool,
    /// 방금 누른 숫자와 시각. 1초 안에 숫자를 하나 더 누르면 두 자리 단계(10~14)로 간다.
    digit: Option<(usize, Instant)>,
    job: Option<Job>,
    /// 대시보드에서 t로 튜토리얼에 들어갈 때 맡겨 둔 대시보드 작업. 돌아오면 되찾는다.
    saved_job: Option<Job>,
    /// 데이터 보기(v). 한 번 열면 남겨 두어 전체 판정 결과를 다시 쓴다.
    viewer: Option<Viewer>,
    quit: bool,
}

pub fn run_dashboard(opts: &TuiOptions) -> std::io::Result<()> {
    let mut app = App::new(Mode::Run, opts);
    let threads = opts.threads;
    app.job = Some(Job::spawn(app.path.clone(), threads));
    run_app(app)
}

pub fn run_tutorial(opts: &TuiOptions) -> std::io::Result<()> {
    run_app(App::new(Mode::Tutorial, opts))
}

// [튜토리얼 13 시작]
/// 터미널을 되돌리는 보초. 사라질 때(함수 끝, `?`로 나갈 때) drop이 불린다.
struct TerminalGuard;
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        ratatui::restore();
    }
}
// [튜토리얼 13 끝]

fn run_app(mut app: App) -> std::io::Result<()> {
    let mut terminal = ratatui::init(); // 원시 모드 + 대체 화면. 패닉이 나도 터미널을 되돌린다.
    let _restore = TerminalGuard; // 이 함수가 어떻게 끝나든 _restore가 사라지며 화면을 되돌린다
    event_loop(&mut terminal, &mut app)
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
            show_try: false,
            digit: None,
            job: None,
            saved_job: None,
            viewer: None,
            quit: false,
        }
    }

    fn on_key(&mut self, code: KeyCode, ctrl_c: bool) {
        // q는 어디서나 끝내기.
        if ctrl_c || code == KeyCode::Char('q') {
            self.quit = true;
            return;
        }
        if self.mode == Mode::Tutorial {
            self.on_tutorial_key(code);
            return;
        }
        if self.view == View::Data {
            if self.viewer.as_mut().is_some_and(|v| v.on_key(code)) {
                self.view = View::Dashboard; // v나 Esc: 대시보드로
            }
            return;
        }
        match code {
            KeyCode::Esc => self.quit = true, // 대시보드에서 Esc는 끝내기
            KeyCode::Char('t') => self.enter_tutorial(),
            KeyCode::Char('v') => {
                if self.viewer.is_none() {
                    self.viewer = Some(Viewer::open(&self.path));
                }
                self.view = View::Data;
            }
            KeyCode::Tab => {
                self.view = match self.view {
                    View::Dashboard => View::Measure,
                    _ => View::Dashboard,
                };
            }
            KeyCode::Char('b') => {
                self.view = View::Measure;
                if !self.measuring() {
                    self.start_measure();
                }
            }
            KeyCode::Char('r') if self.view == View::Dashboard && self.job.as_ref().is_none_or(|j| j.is_done()) => {
                self.job = Some(Job::spawn(self.path.clone(), self.threads));
            }
            _ => {}
        }
    }

    /// 튜토리얼 키: ←/→ 또는 Enter로 이전/다음, 숫자 단계로, x 직접 해 보기, t/Esc 대시보드로.
    fn on_tutorial_key(&mut self, code: KeyCode) {
        let last = steps().len();
        match code {
            KeyCode::Esc | KeyCode::Char('t') => self.leave_tutorial(),
            KeyCode::Right | KeyCode::Enter | KeyCode::Char(' ') => {
                if self.step >= last {
                    self.leave_tutorial(); // 마지막 단계 다음은 대시보드
                } else {
                    self.go(self.step + 1);
                }
            }
            KeyCode::Left => self.go(self.step.saturating_sub(1)),
            KeyCode::Char('x') if self.has_try() => self.show_try = !self.show_try,
            KeyCode::Char(c) if c.is_ascii_digit() => self.on_digit(c as usize - '0' as usize),
            _ => {}
        }
    }

    fn go(&mut self, step: usize) {
        self.step = step;
        self.show_try = false;
    }

    /// 지금 단계에 "직접 해 보기"가 있는지. 없으면 x를 숨긴다.
    fn has_try(&self) -> bool {
        (1..=steps().len()).contains(&self.step) && tryit(&steps()[self.step - 1].number).is_some()
    }

    /// 숫자 키. 1~9는 바로 그 단계로. 1을 누르고 1초 안에 0~4를 누르면 10~14단계로.
    fn on_digit(&mut self, d: usize) {
        let last = steps().len();
        if let Some((first, at)) = self.digit.take() {
            let n = first * 10 + d;
            if at.elapsed() < Duration::from_secs(1) && (10..=last).contains(&n) {
                self.go(n);
                return;
            }
        }
        if (1..=last.min(9)).contains(&d) {
            self.go(d);
        }
        if d * 10 <= last {
            self.digit = Some((d, Instant::now()));
        }
    }

    /// 대시보드에서 튜토리얼로. 대시보드 작업은 맡겨 두고(뒤에서 계속 돈다) 목차부터 연다.
    fn enter_tutorial(&mut self) {
        self.saved_job = self.job.take();
        self.mode = Mode::Tutorial;
        self.view = View::Dashboard;
        self.go(0);
    }

    /// 튜토리얼에서 대시보드로. 맡겨 둔 작업을 되찾고, 없으면(tutorial 명령으로 시작한 경우) 새로 돌린다.
    fn leave_tutorial(&mut self) {
        self.job = self.saved_job.take();
        if self.job.is_none() {
            self.job = Some(Job::spawn(self.path.clone(), self.threads));
        }
        self.mode = Mode::Run;
        self.view = View::Dashboard;
        self.show_try = false;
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

    fn guide(&self) -> &'static Guide {
        if self.view == View::Measure {
            let fallback = self.measure.as_ref().is_some_and(|m| {
                m.lock().expect("잠금이 오염됨").method == Some(Method::SelfBench)
            });
            return if fallback { &MEASURE_FALLBACK } else { &MEASURE };
        }
        match &self.job {
            Some(job) if job.is_done() => &DASH_DONE,
            Some(job) if job.progress.total_lines.load(Ordering::Relaxed) > 0 => &DASH_RUNNING,
            _ => &DASH_READING,
        }
    }

    fn draw(&self, frame: &mut Frame) {
        if self.mode == Mode::Tutorial {
            let [title, body, help] =
                Layout::vertical([Constraint::Length(1), Constraint::Min(10), Constraint::Length(1)]).areas(frame.area());
            self.draw_title(frame, title);
            tutorial_view::draw(frame, body, self.step, self.show_try);
            self.draw_help(frame, help);
            return;
        }
        if self.view == View::Data {
            let [title, body, help] =
                Layout::vertical([Constraint::Length(1), Constraint::Min(10), Constraint::Length(1)]).areas(frame.area());
            self.draw_title(frame, title);
            if let Some(v) = &self.viewer {
                v.draw(frame, body);
            }
            self.draw_help(frame, help);
            return;
        }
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
                // 세로 40줄 이상이면 맨 위에 "이 앱이 하는 일" 칸. 최근 오류 칸(5줄 + 테두리)은 남긴다.
                let intro_h = if frame.area().height >= 40 { intro_rows(body.width).len() as u16 + 2 } else { 0 };
                let intro_h = intro_h.min(body.height.saturating_sub(8 + 7));
                let intro_h = if intro_h > 2 { intro_h } else { 0 };
                let [intro, body] = Layout::vertical([Constraint::Length(intro_h), Constraint::Min(0)]).areas(body);
                if intro_h > 0 {
                    let block = Block::bordered().title(" 이 앱이 하는 일 ").border_style(Style::new().fg(Color::Cyan));
                    frame.render_widget(Paragraph::new(intro_rows(body.width)).block(block), intro);
                }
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
            View::Data => {} // 위에서 따로 그림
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
                Line::from("b를 누르면 두 구현을 스레드 1개, 4개, 8개로 돌리는 명령 6개의 시간을 잽니다."),
                Line::from(format!("hyperfine이 있으면 hyperfine --warmup {} --runs {}로, 없으면 자체 bench로 잽니다.", bench_runner::WARMUP, bench_runner::RUNS)),
                Line::from("Python 쪽이 오래 걸려서 전체 30초 안팎이 걸립니다(이 컴퓨터 기준). 측정하는 동안에는 파일을 고치지 마세요."),
            ];
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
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
                "방법: hyperfine이 없어 자체 bench로 대신 (1번 버리고 {}번, 파일 읽기 + 처리, 프로세스 시작 시간은 빠짐)",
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
        // 안내 문장 한 줄일 때만 접는다. 에러 목록은 한 줄에 하나씩 두어 줄 수 계산(room)을 지킨다.
        let mut wrap = false;
        let running = self.bacon_running();
        let border = match read_status(&self.bacon_file) {
            CompilerStatus::Missing => {
                wrap = true;
                lines.push(Line::from(format!(
                    "bacon(저장할 때마다 cargo check를 돌리는 도구)이 꺼져 있습니다: {} 파일이 없습니다. sh demo/start.sh로 띄우면 여기에 검사 결과가 나옵니다.",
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
        let text = Paragraph::new(lines).block(block);
        frame.render_widget(if wrap { text.wrap(Wrap { trim: false }) } else { text }, area);
    }

    fn draw_title(&self, frame: &mut Frame, area: Rect) {
        // 지금 화면 이름을 경로보다 앞에 둔다. 경로가 길면 오른쪽이 잘리기 때문이다.
        let view = match (self.view, self.mode) {
            (View::Measure, _) => String::from("속도 측정"),
            (View::Data, _) => String::from("데이터 보기"),
            (View::Dashboard, Mode::Run) => String::from("대시보드"),
            (View::Dashboard, Mode::Tutorial) => match steps().get(self.step.wrapping_sub(1)) {
                Some(s) => format!("튜토리얼 {}/{} {}", self.step, steps().len(), s.title),
                None => String::from("튜토리얼 목차"),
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
        // 공유 목록(Mutex)에서 최근 오류를 읽어 온다.
        let lines: Vec<Line> = match &self.job {
            Some(job) => {
                let recent = job.progress.recent.lock().expect("잠금이 오염됨");
                recent.iter().map(|s| Line::from(s.clone())).collect()
            }
            None => Vec::new(),
        };
        let block = Block::bordered().title(" 최근 오류 ");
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
        if self.view == View::Data {
            if self.viewer.as_ref().is_some_and(|v| v.typing()) {
                return vec![("숫자", "줄 번호", "번호"), ("Enter", "가기", "가기"), ("Esc", "그만", "그만")];
            }
            return vec![
                ("↑/↓ PgUp/PgDn", "이동", "이동"),
                ("g", "줄 번호로", "줄"),
                ("f", "걸러 보기", "거르기"),
                ("c", "튜토리얼 청구", "청구"),
                ("Esc", "대시보드", "뒤로"),
                ("q", "끝내기", "끝"),
            ];
        }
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
                items.push(("v", "데이터 보기", "데이터"));
                items.push(("b", "속도 측정", "측정")); // Tab도 측정 화면으로 가지만, 95칸에 맞추려고 메뉴에서는 뺐다
            }
            (View::Data, _) => {}
            (View::Dashboard, Mode::Tutorial) => {
                if self.has_try() {
                    if self.show_try {
                        items.push(("x", "코드로 돌아가기", "코드"));
                    } else {
                        items.push(("x", "직접 해 보기", "해 보기"));
                    }
                }
                items.push(("←/→ 또는 Enter", "이전/다음", "이전/다음"));
                items.push(("1~14", "단계로", "단계"));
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
        let busy = if self.mode == Mode::Tutorial || self.view == View::Data {
            None // 튜토리얼과 데이터 보기에서는 대시보드 작업이 뒤에서 돌아도 표시하지 않는다
        } else if self.measuring() {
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

/// "이 앱이 하는 일" 칸의 줄들. 꼬리표(10칸) 뒤에 띄어쓰기 단위로 접는다.
fn intro_rows(width: u16) -> Vec<Line<'static>> {
    let cols = (width as usize).saturating_sub(2 + 10).max(20);
    let mut lines = Vec::new();
    for (label, text) in INTRO {
        for (i, part) in tutorial_view::word_wrap(text, cols).into_iter().enumerate() {
            let head = if i == 0 { format!("{:<w$}", label, w = 10 - (tutorial_view::width(label) - label.chars().count())) } else { " ".repeat(10) };
            lines.push(Line::from(vec![
                Span::styled(head, Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Span::raw(part),
            ]));
        }
    }
    lines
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
            + if a.mode == Mode::Run && a.view != View::Data { 12 } else { 1 } // 앞 공백과 "처리 중... " (튜토리얼, 데이터 보기에서는 안 보임)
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
    fn arrows_digits_and_x_move_through_steps() {
        let mut a = app(Mode::Run);
        a.on_key(KeyCode::Char('t'), false);
        a.on_key(KeyCode::Enter, false);
        assert_eq!(a.step, 1);
        a.on_key(KeyCode::Right, false);
        a.on_key(KeyCode::Left, false);
        assert_eq!(a.step, 1);
        a.on_key(KeyCode::Char('x'), false);
        assert!(a.show_try);
        a.on_key(KeyCode::Right, false); // 단계를 옮기면 코드 화면으로
        assert!(a.step == 2 && !a.show_try);
        a.on_key(KeyCode::Char('7'), false);
        assert_eq!(a.step, 7);
        a.on_key(KeyCode::Char('1'), false);
        a.on_key(KeyCode::Char('2'), false); // 1초 안에 1, 2 -> 12단계
        assert_eq!(a.step, 12);
        a.on_key(KeyCode::Char('1'), false);
        a.on_key(KeyCode::Char('4'), false);
        assert_eq!(a.step, 14);
        a.on_key(KeyCode::Enter, false); // 마지막 다음은 대시보드
        assert!(a.mode == Mode::Run && !a.quit);
    }

    /// 화면을 실제로 그려 글자만 뽑는다.
    fn render(a: &App, w: u16, h: u16) -> String {
        let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).expect("테스트 화면");
        terminal.draw(|f| a.draw(f)).expect("그리기");
        let buf = terminal.backend().buffer().clone();
        let mut out = String::new();
        for y in 0..h {
            let mut skip = 0;
            for x in 0..w {
                if skip > 0 {
                    skip -= 1;
                    continue;
                }
                let sym = buf[(x, y)].symbol();
                skip = Span::raw(sym).width().saturating_sub(1);
                out.push_str(sym);
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn every_step_fits_in_95_and_160_columns() {
        // 발표 화면 왼쪽 칸(95x45)과 창 전체(160x45). 코드가 잘리면 "… N줄 더"가 보인다.
        for (w, h) in [(95u16, 45u16), (160, 45)] {
            let mut a = app(Mode::Tutorial);
            for step in 0..=steps().len() {
                a.go(step);
                let screen = render(&a, w, h);
                assert!(!screen.contains("줄 더"), "{}x{} {}단계 코드가 넘침\n{}", w, h, step, screen);
                if step == 0 {
                    assert!(screen.contains("14. "), "목차가 다 보여야 함\n{}", screen);
                    continue;
                }
                let s = &steps()[step - 1];
                let contrast = [s.rust_vs.line(), s.python_vs.line(), s.note.clone()];
                for text in s.explain.iter().chain(contrast.iter()).filter(|t| !t.is_empty()) {
                    let last_word = text.split(' ').next_back().unwrap_or("");
                    assert!(screen.contains(last_word), "{}x{} {}단계 설명 끝 '{}'이 안 보임\n{}", w, h, step, last_word, screen);
                }
                for line in crate::tutorial::track(&s.number) {
                    let tail: String = line.chars().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect();
                    assert!(screen.contains(tail.trim()), "{}x{} {}단계 따라가기 '{}'\n{}", w, h, step, tail, screen);
                }
                // 직접 해 보기: 에러 코드와 위치 줄, Python 출력의 마지막 줄이 보여야 한다
                a.show_try = true;
                let screen = render(&a, w, h);
                let (rust, _, python) = tryit(&s.number).expect("저장한 결과");
                let code = rust.lines().find(|l| l.starts_with("error[")).expect("에러 줄");
                assert!(screen.contains(&code[..12]), "{}x{} {}단계 에러 코드\n{}", w, h, step, screen);
                let at = rust.lines().find(|l| l.trim_start().starts_with("-->")).expect("위치 줄").trim();
                assert!(screen.replace(' ', "").contains(&at.replace(' ', "")), "{}x{} {}단계 위치 {}\n{}", w, h, step, at, screen);
                let last = python.trim_end().lines().last().unwrap_or("");
                let probe: String = last.chars().take(12).collect();
                assert!(screen.contains(&probe), "{}x{} {}단계 Python 마지막 줄 '{}'\n{}", w, h, step, probe, screen);
                a.show_try = false;
            }
        }
    }

    /// 튜토리얼 화면을 파일로 저장한다(사람이 눈으로 보려고). TUTORIAL_DUMP=폴더 cargo test dump_tutorial -- --ignored
    #[test]
    #[ignore]
    fn dump_tutorial_screens() {
        let dir = std::env::var("TUTORIAL_DUMP").expect("TUTORIAL_DUMP=폴더");
        for (w, h) in [(95u16, 45u16), (160, 45)] {
            let mut a = app(Mode::Tutorial);
            for step in 0..=steps().len() {
                a.go(step);
                for x in [false, true] {
                    a.show_try = x;
                    let name = format!("{}/{}x{}-{:02}{}.txt", dir, w, h, step, if x { "-x" } else { "" });
                    std::fs::write(name, render(&a, w, h)).expect("저장");
                }
            }
        }
    }

    #[test]
    fn menu_fits_in_95_columns() {
        // 발표 화면 왼쪽 칸이 95칸이다. 긴 설명이 넘치면 짧은 설명을 쓰는데, 둘 중 하나는 들어가야 한다.
        for mode in [Mode::Run, Mode::Tutorial] {
            for view in [View::Dashboard, View::Measure, View::Data] {
                for step in [0, 1, 14] {
                    let mut a = app(mode);
                    a.view = view;
                    a.step = step;
                    assert!(menu_width(&a, false) <= 95 || menu_width(&a, true) <= 95);
                }
            }
        }
        let mut a = app(Mode::Tutorial);
        a.step = 3;
        assert!(menu_width(&a, false) <= 95, "튜토리얼 메뉴는 긴 설명으로 들어가야 함");
        let a = app(Mode::Run);
        assert!(menu_width(&a, false) <= 95, "대시보드 메뉴는 긴 설명으로 들어가야 함");
        let mut a = app(Mode::Run);
        a.on_key(KeyCode::Char('v'), false);
        assert!(menu_width(&a, false) <= 95, "데이터 보기 메뉴는 긴 설명으로 들어가야 함");
    }

    #[test]
    fn v_opens_data_view_and_esc_or_v_returns() {
        let mut a = app(Mode::Run);
        a.on_key(KeyCode::Char('v'), false);
        assert!(a.view == View::Data && a.viewer.is_some());
        a.on_key(KeyCode::Char('g'), false);
        a.on_key(KeyCode::Esc, false); // 줄 번호 입력 중 Esc: 입력만 그만
        assert!(a.view == View::Data && !a.quit);
        a.on_key(KeyCode::Esc, false);
        assert!(a.view == View::Dashboard && !a.quit);
        a.on_key(KeyCode::Char('v'), false);
        a.on_key(KeyCode::Char('v'), false);
        assert!(a.view == View::Dashboard);
        a.on_key(KeyCode::Char('v'), false);
        a.on_key(KeyCode::Char('q'), false);
        assert!(a.quit);
    }
}
