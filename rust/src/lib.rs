//! 보험 청구 처리기. 장(章)마다 모듈이 하나씩 늘어난다.

pub mod bacon;
pub mod bench_runner;
pub mod guide;
pub mod measure;
pub mod model;
pub mod parallel;
pub mod parse;
pub mod process;
#[cfg(feature = "demo-race")]
pub mod race_demo; // [장면 4] 켜면 컴파일 오류가 나야 정상
// pub mod race_demo; // [장면 4] 이 줄의 주석을 풀면 E0499 (잠금 없이 공유 총액 고치기)
pub mod tui;
pub mod tutorial;
pub mod tutorial_view;
pub mod viewer;

/// 1234567 -> "1,234,567". 화면과 bench 출력에서 같이 쓴다.
pub fn comma(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn comma_groups_by_three() {
        assert_eq!(super::comma(0), "0");
        assert_eq!(super::comma(999), "999");
        assert_eq!(super::comma(1000), "1,000");
        assert_eq!(super::comma(1234567), "1,234,567");
    }
}
