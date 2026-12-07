use std::process::ExitCode;
use std::time::Instant;

use claims::comma;
use claims::measure::max_rss_bytes;
use claims::parallel::{run_parallel, Progress};
use claims::parse::{data_lines, ParseError};
use claims::process::Tally;

const USAGE: &str = "사용법: claims <run|bench|tutorial> <csv> [--threads N] [--guide]
  run       대시보드 (--guide를 붙이면 tutorial과 같음)
  bench     화면 없이 결과와 측정값만 출력
  tutorial  기능 하나씩 실행하며 안내 패널을 보여 줌";

/// 명령줄에서 읽은 설정.
struct Args {
    command: String,
    path: String,
    threads: usize,
    guide: bool,
}

fn parse_args(raw: &[String]) -> Result<Args, String> {
    let mut positional = Vec::new();
    let mut threads = 4;
    let mut guide = false;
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
        } else if raw[i] == "--guide" {
            guide = true;
            i += 1;
        } else {
            positional.push(raw[i].clone());
            i += 1;
        }
    }
    match positional.as_slice() {
        [command, path] => Ok(Args { command: command.clone(), path: path.clone(), threads, guide }),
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
        "run" if args.guide => tui_result(claims::tui::run_tutorial(&args.path, args.threads)),
        "run" => tui_result(claims::tui::run_dashboard(&args.path, args.threads)),
        "tutorial" => tui_result(claims::tui::run_tutorial(&args.path, args.threads)),
        _ => {
            eprintln!("{}", USAGE);
            ExitCode::from(2)
        }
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
