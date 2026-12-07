//! 여러 스레드로 나눠 처리하고 결과를 합친다. (05장, 06장에서 진행 상황 공유를 더함)
//!
//! 방법: 줄 목록을 스레드 수만큼 덩어리로 나눈다. 스레드마다 **자기 집계표**를 따로 쓰고,
//! 모두 끝난 뒤 한 번에 합친다. 정답 집계는 공유하지 않으므로 잠금이 필요 없다.
//!
//! 06장: 화면에 진행 상황을 보여 주려고 `Progress`를 공유한다. 스레드는 BATCH줄마다 한 번씩
//! 원자적 정수(AtomicU64)에 더하고, 최근 오류는 Mutex(잠금)로 보호한 목록에 넣는다.
//! Progress는 "보여 주기용"이고, 최종 결과는 여전히 스레드별 집계표를 합친 값이다.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::thread;

use crate::process::{process_lines, Tally};

/// 최근 오류를 몇 개까지 남길지.
pub const KEEP_RECENT: usize = 5;
/// 진행 상황을 몇 줄마다 공유할지.
const BATCH: usize = 8192;

// [튜토리얼 10 시작]
/// 목록의 끝 n개만 남긴다. `<T>`: 원소 타입은 부르는 쪽이 정한다(제네릭). 여기서는 String 목록에 쓴다.
pub fn keep_last<T>(items: &mut Vec<T>, n: usize) {
    let skip = items.len().saturating_sub(n);
    items.drain(..skip);
}
// [튜토리얼 10 끝]

pub struct ParallelResult {
    pub tally: Tally,         // 모든 스레드를 합친 집계표
    pub per_thread: Vec<u64>, // 스레드별 처리한 줄 수
    pub recent: Vec<String>,  // 최근 오류 메시지
}

/// 여러 스레드가 함께 고치는 진행 상황. 모든 필드가 원자적 정수나 Mutex라서
/// `&Progress`(공유 빌림)만으로 여러 스레드가 동시에 고칠 수 있다(= Progress는 Sync).
pub struct Progress {
    pub total_lines: AtomicU64,
    pub per_thread: Vec<AtomicU64>,
    pub paid: AtomicU64,
    pub paid_total: AtomicU64,
    pub rejected: AtomicU64,
    pub review: AtomicU64,
    pub errors: AtomicU64,
    pub recent: Mutex<VecDeque<String>>,
}

impl Progress {
    pub fn new(threads: usize) -> Progress {
        Progress {
            total_lines: AtomicU64::new(0),
            per_thread: (0..threads.max(1)).map(|_| AtomicU64::new(0)).collect(),
            paid: AtomicU64::new(0),
            paid_total: AtomicU64::new(0),
            rejected: AtomicU64::new(0),
            review: AtomicU64::new(0),
            errors: AtomicU64::new(0),
            recent: Mutex::new(VecDeque::new()),
        }
    }

    pub fn done(&self) -> u64 {
        self.per_thread.iter().map(|n| n.load(Ordering::Relaxed)).sum()
    }

    fn add(&self, thread_index: usize, batch: &Tally, recent: Vec<String>) {
        self.per_thread[thread_index].fetch_add(batch.lines, Ordering::Relaxed);
        self.paid.fetch_add(batch.paid, Ordering::Relaxed);
        self.paid_total.fetch_add(batch.paid_total, Ordering::Relaxed);
        self.rejected.fetch_add(batch.rejected, Ordering::Relaxed);
        self.review.fetch_add(batch.review, Ordering::Relaxed);
        self.errors.fetch_add(batch.error_total(), Ordering::Relaxed);
        if !recent.is_empty() {
            // [튜토리얼 13 시작]
            // lock()은 잠금을 얻을 때까지 기다린다. 잠금은 `list`가 사라질 때(이 블록 끝) 자동으로 풀린다.
            let mut list = self.recent.lock().expect("잠금이 오염됨");
            // [튜토리얼 13 끝]
            for line in recent {
                if list.len() == KEEP_RECENT {
                    list.pop_front();
                }
                list.push_back(line);
            }
        }
    }
}

pub fn run_parallel(lines: &[&str], threads: usize, progress: &Progress) -> ParallelResult {
    let threads = threads.max(1);
    let chunk_size = lines.len().div_ceil(threads).max(1);
    progress.total_lines.store(lines.len() as u64, Ordering::Relaxed);

    // thread::scope: 이 블록이 끝나기 전에 안에서 만든 스레드가 모두 끝난다고 보장한다.
    // 그래서 스레드가 `lines`와 `progress`(빌린 값)를 안전하게 쓸 수 있다.
    // [튜토리얼 12 시작]
    let results: Vec<(Tally, Vec<String>)> = thread::scope(|s| {
        let mut handles = Vec::new();
        for (i, chunk) in lines.chunks(chunk_size).enumerate() {
            // [튜토리얼 12 끝]
            let first_line_no = 2 + i * chunk_size; // 머리줄 다음이 2번 줄
            // move: chunk, first_line_no, progress(빌림)를 이 스레드로 넘긴다.
            handles.push(s.spawn(move || {
                let mut tally = Tally::default(); // 스레드 전용 집계표: 공유하지 않는다
                let mut recent = Vec::new();
                // [튜토리얼 05 시작]
                for (b, batch) in chunk.chunks(BATCH).enumerate() {
                    let mut part = Tally::default();
                    let mut part_recent = Vec::new();
                    let line_no = first_line_no + b * BATCH;
                    process_lines(batch, line_no, &mut part, &mut part_recent, KEEP_RECENT);
                    tally.merge(&part);
                    recent.extend(part_recent.iter().cloned());
                    progress.add(i, &part, part_recent);
                }
                // [튜토리얼 05 끝]
                keep_last(&mut recent, KEEP_RECENT);
                // [튜토리얼 12 시작]
                (tally, recent) // 결과를 돌려주면 소유권이 join한 쪽으로 넘어간다
            }));
        }
        handles
            .into_iter()
            .map(|h| h.join().expect("작업 스레드가 비정상 종료함"))
            .collect()
    });
    // [튜토리얼 12 끝]

    // [튜토리얼 01 시작]
    let mut total = Tally::default();
    let mut per_thread = Vec::new();
    let mut recent = Vec::new();
    for (tally, r) in results {
        per_thread.push(tally.lines);
        total.merge(&tally);
        recent.extend(r);
    }
    // [튜토리얼 01 끝]
    keep_last(&mut recent, KEEP_RECENT);
    ParallelResult { tally: total, per_thread, recent }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_result_for_any_thread_count() {
        let lines: Vec<String> = (0..20000)
            .map(|i| match i % 7 {
                0 => format!("C{},실손,{},2026-03-02,누락", i, i * 10),
                1 => format!("C{},화재,99999999,2026-03-02,완료", i),
                2 => String::from("깨진 줄"),
                _ => format!("C{},자동차,{},2026-03-02,완료", i, i * 1000),
            })
            .collect();
        let lines: Vec<&str> = lines.iter().map(|s| s.as_str()).collect();
        let one = run_parallel(&lines, 1, &Progress::new(1)).tally;
        for n in [2, 3, 4, 8, 16, 33] {
            let progress = Progress::new(n);
            assert_eq!(run_parallel(&lines, n, &progress).tally, one, "threads={}", n);
            // 진행 상황 숫자도 최종 결과와 같아야 한다
            assert_eq!(progress.done(), one.lines);
            assert_eq!(progress.paid_total.load(Ordering::Relaxed), one.paid_total);
        }
        assert_eq!(one.accounted(), 20000);
    }
}
