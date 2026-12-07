use std::process::ExitCode;

use claims::comma;
use claims::parse::{data_lines, ParseError};
use claims::process::{process_lines, Tally};

const USAGE: &str = "사용법: claims bench <csv>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, path] if cmd == "bench" => bench(path),
        _ => {
            eprintln!("{}", USAGE);
            ExitCode::from(2)
        }
    }
}

fn bench(path: &str) -> ExitCode {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("{}을(를) 읽지 못함: {}", path, e);
            return ExitCode::FAILURE;
        }
    };
    let lines = data_lines(&text);

    let mut tally = Tally::default();
    let mut recent = Vec::new();
    process_lines(&lines, 2, &mut tally, &mut recent, 3);

    print_tally(&tally);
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
