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
    pub review: u64,                         // 04장: 정밀 심사 건수
    pub errors: [u64; ParseError::KINDS],    // 오류 종류별 건수
}

impl Tally {
    // [튜토리얼 11 시작]
    pub fn error_total(&self) -> u64 {
        self.errors.iter().sum()
    }

    /// 지급 + 반려 + 정밀 심사 + 오류 = 전체 줄. 이 식이 깨지면 어디선가 청구가 사라진 것이다.
    pub fn accounted(&self) -> u64 {
        self.paid + self.rejected + self.review + self.error_total()
    }

    /// 두 구현을 비교하기 위한 한 줄 요약. 이 줄이 같으면 집계 결과가 같다.
    pub fn result_line(&self) -> String {
        let errors: Vec<String> = self.errors.iter().map(|n| n.to_string()).collect();
        // [튜토리얼 11 끝]
        format!(
            "RESULT lines={} paid={} paid_total={} rejected={} review={} errors={}",
            self.lines,
            self.paid,
            self.paid_total,
            self.rejected,
            self.review,
            errors.join("/")
        )
    }

    /// 다른 집계표를 더한다. 스레드별 결과를 합칠 때 쓴다.
    // [튜토리얼 06 시작]
    pub fn merge(&mut self, other: &Tally) {
        self.lines += other.lines;
        self.paid += other.paid;
        self.paid_total += other.paid_total;
        self.rejected += other.rejected;
        self.review += other.review;
        for (mine, theirs) in self.errors.iter_mut().zip(other.errors.iter()) {
            *mine += theirs;
        }
    }
    // [튜토리얼 06 끝]

    pub fn record_payment(&mut self, payment: &Payment) {
        self.paid += 1;
        self.paid_total += payment.amount;
    }
}

/// 지급 알림 발송(흉내). 청구번호가 7로 끝나면 실패한 것으로 친다.
/// 장면 1에서 "알림 실패 -> 재시도" 실수를 재현하는 데 쓴다.
pub fn notify(payment: &Payment) -> bool {
    !payment.claim_id.ends_with('7')
}

/// 청구 한 건을 심사하고 결과를 집계표에 적는다.
/// `claim`을 값으로 받으므로 이 함수가 청구서의 주인이 된다.
// [튜토리얼 03 시작]
pub fn process_claim(claim: Claim, tally: &mut Tally) {
    match claim.review() {
        Verdict::Approve(approved) => {
            // [튜토리얼 03 끝]
            let payment = approved.pay(); // approved는 여기서 소비된다
            tally.record_payment(&payment);
            // let again = approved.pay(); tally.record_payment(&again); // [장면 1] 이 줄의 주석을 풀면 E0382 (같은 승인서로 두 번 지급)

            // [장면 1] 알림이 실패하면 지급을 "다시 시도"하는 실수.
            // `cargo build --features demo-double-pay`로 켠다. 컴파일 오류 E0382가 나야 정상이다.
            #[cfg(feature = "demo-double-pay")]
            if !notify(&payment) {
                let again = approved.pay(); // 같은 승인서로 또 지급
                tally.record_payment(&again);
            }
            // [튜토리얼 03 시작]
        }
        Verdict::Reject(_claim) => tally.rejected += 1,
        Verdict::Escalate(_claim) => tally.review += 1,
    }
}
// [튜토리얼 03 끝]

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
                    recent.push(format!("{}번 줄: {}", first_line_no + i, e)); // e의 Display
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
            "C5,실손,3000001,2026-03-02,완료",
        ];
        let mut tally = Tally::default();
        let mut recent = Vec::new();
        process_lines(&lines, 2, &mut tally, &mut recent, 5);
        assert_eq!(tally.lines, 5);
        assert_eq!(tally.review, 1);
        assert_eq!(tally.accounted(), tally.lines);
        assert_eq!(tally.paid, 2);
        assert_eq!(tally.paid_total, 1500);
        assert_eq!(tally.rejected, 1);
        assert_eq!(tally.error_total(), 1);
        assert_eq!(
            tally.result_line(),
            "RESULT lines=5 paid=2 paid_total=1500 rejected=1 review=1 errors=0/0/0/1/0/0"
        );
        assert_eq!(recent, vec!["4번 줄: 금액이 0 이상 정수가 아님 \"약\"".to_string()]);
    }
}
