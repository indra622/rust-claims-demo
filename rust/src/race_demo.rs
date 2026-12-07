//! [장면 4] 잠금 없이 공유 총액을 여러 스레드가 고치는 잘못된 코드.
//! `cargo build --features demo-race`로 켠다. 컴파일 오류 E0499가 나야 정상이다.
//!
//! 정상 코드(parallel.rs)는 스레드마다 자기 집계표를 쓰고 끝에 합친다.
//! Python 판 python/claims/race.py와 같은 일을 한다.

use std::thread;

use crate::model::Verdict;
use crate::parse::parse_line;

/// 감사 로그(흉내). Python 판처럼 읽기와 쓰기 사이에 끼는 현실적인 작업이다.
fn audit_record(log: &mut Vec<String>, claim_id: &str, amount: u64) {
    log.push(format!("{} 지급 {}원", claim_id, amount));
}

pub fn racy_paid_total(lines: &[&str], threads: usize) -> u64 {
    let mut paid_total = 0u64; // 모든 스레드가 같이 고치는 총액
    let size = lines.len().div_ceil(threads.max(1)).max(1);
    thread::scope(|s| {
        for chunk in lines.chunks(size) {
            let total = &mut paid_total; // 스레드마다 "고칠 수 있는 빌림"을 하나씩 준다
            s.spawn(move || {
                let mut log = Vec::new();
                for line in chunk {
                    let Ok(claim) = parse_line(line) else { continue };
                    if let Verdict::Approve(approved) = claim.review() {
                        let payment = approved.pay();
                        let current = *total; // 1. 총액 읽기
                        audit_record(&mut log, &payment.claim_id, payment.amount); // 2. 감사 로그 기록
                        *total = current + payment.amount; // 3. 총액 쓰기
                    }
                }
            });
        }
    });
    paid_total
}
