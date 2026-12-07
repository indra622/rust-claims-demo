use std::process::ExitCode;
use std::time::Instant;

use claims::comma;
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

fn bench(args: &Args) -> ExitCode {
    let start = Instant::now();
    let text = match std::fs::read_to_string(&args.path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("{}을(를) 읽지 못함: {}", args.path, e);
            return ExitCode::FAILURE;
        }
    };
    let lines = data_lines(&text);
    let result = run_parallel(&lines, args.threads, &Progress::new(args.threads));
    let elapsed = start.elapsed().as_secs_f64();

    print_tally(&result.tally);
    let per_thread: Vec<String> = result.per_thread.iter().map(|n| comma(*n)).collect();
    println!("스레드 {}개, 스레드별 줄 수: {}", args.threads, per_thread.join(" / "));
    println!("경과 시간: {:.3}초 (파일 읽기 포함)", elapsed);
    ExitCode::SUCCESS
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
