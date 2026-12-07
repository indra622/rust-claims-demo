//! 청구를 심사하고 결과를 센다. (03장부터)

use crate::model::{Claim, Payment, Verdict};
use crate::parse::{parse_line, ParseError};

/// 집계표. 두 구현이 같은 입력에서 이 숫자들을 똑같이 내야 한다.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tally {
    pub lines: u64,                          // 읽은 데이터 줄 수
    pub paid: u64,                           // 지급 건수
    pub paid_total: u64,                     // 지급 총액(원)
    pub rejected: u64,                       // 반려 건수
    pub errors: [u64; ParseError::KINDS],    // 오류 종류별 건수
}

impl Tally {
    pub fn error_total(&self) -> u64 {
        self.errors.iter().sum()
    }

    pub fn record_payment(&mut self, payment: &Payment) {
        self.paid += 1;
        self.paid_total += payment.amount;
    }
}

/// 청구 한 건을 심사하고 결과를 집계표에 적는다.
/// `claim`을 값으로 받으므로 이 함수가 청구서의 주인이 된다.
pub fn process_claim(claim: Claim, tally: &mut Tally) {
    match claim.review() {
        Verdict::Approve(approved) => {
            let payment = approved.pay(); // approved는 여기서 소비된다
            tally.record_payment(&payment);
        }
        Verdict::Reject(_claim) => tally.rejected += 1,
    }
}

/// 여러 줄을 차례로 처리한다. `first_line_no`는 lines[0]의 파일 줄 번호다.
/// 최근 오류 메시지는 `recent`에 최대 `keep`개까지 남긴다.
pub fn process_lines(
    lines: &[&str],
    first_line_no: usize,
    tally: &mut Tally,
    recent: &mut Vec<String>,
    keep: usize,
) {
    for (i, line) in lines.iter().enumerate() {
        tally.lines += 1;
        match parse_line(line) {
            Ok(claim) => process_claim(claim, tally),
            Err(e) => {
                tally.errors[e.kind()] += 1;
                if recent.len() == keep && keep > 0 {
                    recent.remove(0);
                }
                if keep > 0 {
                    recent.push(format!("{}번 줄: {}", first_line_no + i, e.message()));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_each_outcome() {
        let lines = [
            "C1,실손,1000,2026-03-02,완료",
            "C2,실손,2000,2026-03-02,누락",
            "C3,실손,약,2026-03-02,완료",
            "C4,자동차,500,2026-03-02,보완중",
        ];
        let mut tally = Tally::default();
        let mut recent = Vec::new();
        process_lines(&lines, 2, &mut tally, &mut recent, 5);
        assert_eq!(tally.lines, 4);
        assert_eq!(tally.paid, 2);
        assert_eq!(tally.paid_total, 1500);
        assert_eq!(tally.rejected, 1);
        assert_eq!(tally.error_total(), 1);
        assert_eq!(recent, vec!["4번 줄: 금액이 0 이상 정수가 아님 \"약\"".to_string()]);
    }
}
