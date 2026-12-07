use std::process::ExitCode;

use claims::comma;
use claims::parse::{data_lines, parse_line, ParseError};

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

/// 02장: 파일을 읽고 줄마다 parse_line을 불러 성공과 오류를 센다.
fn bench(path: &str) -> ExitCode {
    // 파일 읽기도 실패할 수 있다. Result를 match로 열어 본다.
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("{}을(를) 읽지 못함: {}", path, e);
            return ExitCode::FAILURE;
        }
    };
    let lines = data_lines(&text);

    let mut ok = 0u64;
    let mut errors = [0u64; ParseError::KINDS];
    for (i, line) in lines.iter().enumerate() {
        match parse_line(line) {
            Ok(_claim) => ok += 1,
            Err(e) => {
                if errors.iter().sum::<u64>() < 3 {
                    println!("  {}번 줄: {}", i + 2, e.message()); // +2: 머리줄과 1부터 세기
                }
                errors[e.kind()] += 1;
            }
        }
    }
    println!("전체 줄: {}", comma(lines.len() as u64));
    println!("읽은 청구: {}", comma(ok));
    println!("오류: {}", comma(errors.iter().sum()));
    for (kind, n) in errors.iter().enumerate() {
        println!("  {}: {}", ParseError::kind_name(kind), comma(*n));
    }
    ExitCode::SUCCESS
}
