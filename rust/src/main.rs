use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use claims::comma;
use claims::measure::max_rss_bytes;
use claims::parallel::{run_parallel, Progress};
use claims::parse::{data_lines, ParseError};
use claims::process::Tally;

const USAGE: &str = "사용법: claims <run|bench|tutorial> <csv> [--threads N] [--guide]
                     [--measure-out 폴더] [--bacon-file 파일] [--python-app 파일]
  run       대시보드 (--guide를 붙이면 tutorial과 같음). v: 데이터 보기, b: hyperfine 속도 측정, Tab: 화면 바꾸기
  bench     화면 없이 결과와 측정값만 출력
  tutorial  Rust 개념 튜토리얼(14단계)부터 엶. 끝나면 대시보드로 감
  --measure-out  hyperfine 결과(JSON) 폴더. 기본: 임시 폴더 아래 claims-measure
  --bacon-file   bacon 위치 파일. 기본: rust/.bacon-locations (저장소 맨 위에서 실행할 때)
  --python-app   Python 판 진입점. 기본: python/app.py";

/// 명령줄에서 읽은 설정.
struct Args {
    command: String,
    path: String,
    threads: usize,
    guide: bool,
    measure_out: Option<String>,
    bacon_file: Option<String>,
    python_app: Option<String>,
}

fn parse_args(raw: &[String]) -> Result<Args, String> {
    let mut positional = Vec::new();
    let mut threads = 4;
    let mut guide = false;
    let (mut measure_out, mut bacon_file, mut python_app) = (None, None, None);
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--threads" {
            let value = raw.get(i + 1).ok_or("--threads 다음에 숫자가 필요함")?;
            threads = value
                .parse::<usize>()
                .ok()
                .filter(|n| *n >= 1)
                .ok_or(format!("--threads 값이 1 이상 정수가 아님: {}", value))?;
            i += 2;
        } else if ["--measure-out", "--bacon-file", "--python-app"].contains(&raw[i].as_str()) {
            let value = raw.get(i + 1).ok_or(format!("{} 다음에 경로가 필요함", raw[i]))?.clone();
            match raw[i].as_str() {
                "--measure-out" => measure_out = Some(value),
                "--bacon-file" => bacon_file = Some(value),
                _ => python_app = Some(value),
            }
            i += 2;
        } else if raw[i] == "--guide" {
            guide = true;
            i += 1;
        } else {
            positional.push(raw[i].clone());
            i += 1;
        }
    }
    match positional.as_slice() {
        [command, path] => Ok(Args {
            command: command.clone(),
            path: path.clone(),
            threads,
            guide,
            measure_out,
            bacon_file,
            python_app,
        }),
        _ => Err(String::from(USAGE)),
    }
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse_args(&raw) {
        Ok(args) => args,
        Err(msg) => {
            eprintln!("{}", msg);
            return ExitCode::from(2);
        }
    };
    match args.command.as_str() {
        "bench" => bench(&args),
        "run" if args.guide => tui_result(claims::tui::run_tutorial(&tui_options(&args))),
        "run" => tui_result(claims::tui::run_dashboard(&tui_options(&args))),
        "tutorial" => tui_result(claims::tui::run_tutorial(&tui_options(&args))),
        _ => {
            eprintln!("{}", USAGE);
            ExitCode::from(2)
        }
    }
}

fn tui_options(args: &Args) -> claims::tui::TuiOptions {
    let pick = |v: &Option<String>, default: PathBuf| v.as_ref().map(PathBuf::from).unwrap_or(default);
    claims::tui::TuiOptions {
        path: args.path.clone(),
        threads: args.threads,
        measure_out: pick(&args.measure_out, std::env::temp_dir().join("claims-measure")),
        bacon_file: pick(&args.bacon_file, PathBuf::from("rust/.bacon-locations")),
        python_app: pick(&args.python_app, PathBuf::from("python/app.py")),
    }
}

fn tui_result(r: std::io::Result<()>) -> ExitCode {
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("터미널 오류: {}", e);
            ExitCode::FAILURE
        }
    }
}

/// 화면 없이 처리하고 결과와 측정값만 출력한다. (07장에서 측정을 자세히 함)
fn bench(args: &Args) -> ExitCode {
    let t0 = Instant::now();
    let text = match std::fs::read_to_string(&args.path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("{}을(를) 읽지 못함: {}", args.path, e);
            return ExitCode::FAILURE;
        }
    };
    let lines = data_lines(&text);
    let read_s = t0.elapsed().as_secs_f64();

    let t1 = Instant::now();
    let result = run_parallel(&lines, args.threads, &Progress::new(args.threads));
    let process_s = t1.elapsed().as_secs_f64();
    let total_s = t0.elapsed().as_secs_f64();

    println!("구현: Rust | 스레드 {}개 | 파일 {}", args.threads, args.path);
    print_tally(&result.tally);
    let per_thread: Vec<String> = result.per_thread.iter().map(|n| comma(*n)).collect();
    println!("스레드별 줄 수: {}", per_thread.join(" / "));
    print_timing("rust", args.threads, result.tally.lines, read_s, process_s, total_s, max_rss_bytes());
    ExitCode::SUCCESS
}

/// 측정값 출력. 사람이 읽는 줄과, 스크립트가 읽는 TIMING 줄을 같이 찍는다.
fn print_timing(name: &str, threads: usize, lines: u64, read_s: f64, process_s: f64, total_s: f64, rss: Option<u64>) {
    let rate = if process_s > 0.0 { lines as f64 / process_s } else { 0.0 };
    let rss_mb = rss.map(|b| b as f64 / 1_048_576.0);
    println!("시간: 읽기 {:.3}초 + 처리 {:.3}초 = {:.3}초", read_s, process_s, total_s);
    println!("처리량: 초당 {}건 (처리 시간 기준)", comma(rate as u64));
    match rss_mb {
        Some(mb) => println!("최대 메모리(RSS): {:.1} MiB", mb),
        None => println!("최대 메모리(RSS): 측정 못 함"),
    }
    println!(
        "TIMING impl={} threads={} read_s={:.4} process_s={:.4} total_s={:.4} rows_per_s={:.0} max_rss_mib={}",
        name,
        threads,
        read_s,
        process_s,
        total_s,
        rate,
        rss_mb.map(|mb| format!("{:.1}", mb)).unwrap_or_else(|| String::from("NA"))
    );
}

fn print_tally(t: &Tally) {
    println!("전체 줄: {}", comma(t.lines));
    println!("지급: {}건, 총액 {}원", comma(t.paid), comma(t.paid_total));
    println!("반려: {}건", comma(t.rejected));
    println!("정밀 심사: {}건", comma(t.review));
    println!("오류: {}건", comma(t.error_total()));
    for (kind, n) in t.errors.iter().enumerate() {
        println!("  {}: {}", ParseError::kind_name(kind), comma(*n));
    }
    let ok = if t.accounted() == t.lines { "맞음" } else { "안 맞음!" };
    println!("합계 확인: 지급+반려+정밀 심사+오류 = {} / 전체 {} ({})", comma(t.accounted()), comma(t.lines), ok);
    println!("{}", t.result_line());
}
