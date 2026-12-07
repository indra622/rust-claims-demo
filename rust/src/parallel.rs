//! 여러 스레드로 나눠 처리하고 결과를 합친다. (05장)
//!
//! 방법: 줄 목록을 스레드 수만큼 덩어리로 나눈다. 스레드마다 **자기 집계표**를 따로 쓰고,
//! 모두 끝난 뒤 한 번에 합친다. 공유하는 값을 고치지 않으므로 잠금(lock)이 필요 없다.

use std::thread;

use crate::process::{process_lines, Tally};

/// 스레드마다 남길 최근 오류 수.
pub const KEEP_RECENT: usize = 5;

pub struct ParallelResult {
    pub tally: Tally,          // 모든 스레드를 합친 집계표
    pub per_thread: Vec<u64>,  // 스레드별 처리한 줄 수
    pub recent: Vec<String>,   // 최근 오류 메시지
}

pub fn run_parallel(lines: &[&str], threads: usize) -> ParallelResult {
    let threads = threads.max(1);
    let chunk_size = lines.len().div_ceil(threads).max(1);

    // thread::scope: 이 블록이 끝나기 전에 안에서 만든 스레드가 모두 끝난다고 보장한다.
    // 그래서 스레드가 `lines`(빌린 값)를 안전하게 읽을 수 있다.
    let results: Vec<(Tally, Vec<String>)> = thread::scope(|s| {
        let mut handles = Vec::new();
        for (i, chunk) in lines.chunks(chunk_size).enumerate() {
            let first_line_no = 2 + i * chunk_size; // 머리줄 다음이 2번 줄
            // move: chunk와 first_line_no를 이 스레드로 넘긴다.
            // chunk는 &[&str](빌린 조각)이고, 읽기만 하는 빌림은 여러 스레드가 동시에 가져도 된다(Sync).
            handles.push(s.spawn(move || {
                let mut tally = Tally::default(); // 스레드 전용 집계표: 공유하지 않는다
                let mut recent = Vec::new();
                process_lines(chunk, first_line_no, &mut tally, &mut recent, KEEP_RECENT);
                (tally, recent) // 결과를 돌려주면 소유권이 join한 쪽으로 넘어간다
            }));
        }
        handles
            .into_iter()
            .map(|h| h.join().expect("작업 스레드가 비정상 종료함"))
            .collect()
    });

    let mut total = Tally::default();
    let mut per_thread = Vec::new();
    let mut recent = Vec::new();
    for (tally, r) in results {
        per_thread.push(tally.lines);
        total.merge(&tally);
        recent.extend(r);
    }
    let skip = recent.len().saturating_sub(KEEP_RECENT);
    recent.drain(..skip);
    ParallelResult { tally: total, per_thread, recent }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_result_for_any_thread_count() {
        let lines: Vec<String> = (0..1000)
            .map(|i| match i % 7 {
                0 => format!("C{},실손,{},2026-03-02,누락", i, i * 10),
                1 => format!("C{},화재,99999999,2026-03-02,완료", i),
                2 => String::from("깨진 줄"),
                _ => format!("C{},자동차,{},2026-03-02,완료", i, i * 1000),
            })
            .collect();
        let lines: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
        let one = run_parallel(&lines, 1).tally;
        for n in [2, 3, 4, 8, 16, 2000] {
            assert_eq!(run_parallel(&lines, n).tally, one, "threads={}", n);
        }
        assert_eq!(one.accounted(), 1000);
    }
}
