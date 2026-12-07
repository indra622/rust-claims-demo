//! CSV 한 줄을 Claim으로 바꾼다. 실패하면 이유를 담은 ParseError를 돌려준다. (02장)
//!
//! 검사 순서(Python 판과 같아야 오류 종류별 건수가 맞는다):
//! 필드 수 -> 청구번호 -> 상품 -> 금액 -> 접수일 -> 서류 상태

use std::fmt;

use crate::model::{Claim, Docs, Product};

/// 줄이 깨진 이유. 각 경우에 필요한 정보를 같이 담는다.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    FieldCount(usize),      // 필드 수가 5가 아님 (빈 줄도 여기에 걸린다)
    EmptyId,                // 청구번호가 비었음
    UnknownProduct(String), // 모르는 상품 이름
    BadAmount(String),      // 금액이 0 이상 정수가 아님
    BadDate(String),        // 날짜 형식이 아님
    UnknownDocs(String),    // 모르는 서류 상태
}

impl ParseError {
    /// 오류 종류 개수. 종류별 집계 배열의 길이로 쓴다.
    pub const KINDS: usize = 6;

    /// 종류 번호(0..KINDS). 집계 배열의 칸 번호로 쓴다.
    pub fn kind(&self) -> usize {
        match self {
            ParseError::FieldCount(_) => 0,
            ParseError::EmptyId => 1,
            ParseError::UnknownProduct(_) => 2,
            ParseError::BadAmount(_) => 3,
            ParseError::BadDate(_) => 4,
            ParseError::UnknownDocs(_) => 5,
        }
    }

    /// 종류 이름. bench 출력에서 두 구현을 비교할 때 쓴다.
    pub fn kind_name(kind: usize) -> &'static str {
        ["field_count", "empty_id", "product", "amount", "date", "docs"][kind]
    }

    /// 사람이 읽을 설명.
    pub fn message(&self) -> String {
        match self {
            ParseError::FieldCount(n) => format!("필드가 {}개 (5개여야 함)", n),
            ParseError::EmptyId => String::from("청구번호가 비었음"),
            ParseError::UnknownProduct(s) => format!("모르는 상품 \"{}\"", s),
            ParseError::BadAmount(s) => format!("금액이 0 이상 정수가 아님 \"{}\"", s),
            ParseError::BadDate(s) => format!("날짜 형식이 아님 \"{}\"", s),
            ParseError::UnknownDocs(s) => format!("모르는 서류 상태 \"{}\"", s),
        }
    }
}

// [튜토리얼 10 시작]
/// Display 트레이트: `{}`로 찍을 때의 모양을 정한다. 최근 오류 목록이 이 모양을 쓴다.
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message())
    }
}
// [튜토리얼 10 끝]

/// CSV 한 줄을 읽는다. 성공하면 Ok(Claim), 실패하면 Err(ParseError).
/// 호출하는 쪽은 둘 중 무엇인지 확인하지 않고는 Claim을 꺼낼 수 없다.
// [튜토리얼 07 시작]
pub fn parse_line(line: &str) -> Result<Claim, ParseError> {
    let fields: Vec<&str> = line.split(',').collect(); // 조각 5개: 모두 line을 빌린 &str
// [튜토리얼 07 끝]
    if fields.len() != 5 {
        return Err(ParseError::FieldCount(fields.len()));
    }
    if fields[0].is_empty() {
        return Err(ParseError::EmptyId);
    }
    // [튜토리얼 09 시작]
    let product = match Product::from_label(fields[1]) {
        Some(p) => p,
        None => return Err(ParseError::UnknownProduct(fields[1].to_string())),
    };
    let amount = parse_amount(fields[2])?; // `?`: Err면 바로 돌려주고, Ok면 안의 값을 꺼낸다
    if !is_date(fields[3]) {
        return Err(ParseError::BadDate(fields[3].to_string()));
    }
    let docs = Docs::from_label(fields[4])
        .ok_or_else(|| ParseError::UnknownDocs(fields[4].to_string()))?;
    // [튜토리얼 09 끝]

    // [튜토리얼 07 시작]
    Ok(Claim {
        id: fields[0].to_string(), // 오래 보관할 값만 to_string()으로 복사해 자기 String을 만든다
        product,
        amount,
        received: fields[3].to_string(),
        docs,
    })
    // [튜토리얼 07 끝]
}

/// 금액: 1~12자리 ASCII 숫자만 허용한다. ("+5", "-5", "1,000", "약5" 모두 오류)
fn parse_amount(text: &str) -> Result<u64, ParseError> {
    let ok = !text.is_empty() && text.len() <= 12 && text.bytes().all(|b| b.is_ascii_digit());
    if !ok {
        return Err(ParseError::BadAmount(text.to_string()));
    }
    // 위에서 자리 수와 숫자만 확인했으므로 여기서는 실패하지 않는다.
    Ok(text.parse::<u64>().expect("12자리 이하 숫자"))
}

/// 날짜: YYYY-MM-DD, 월 01~12, 일 01~31만 확인한다(달력 검사는 하지 않음).
fn is_date(text: &str) -> bool {
    let b = text.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits_ok = b
        .iter()
        .enumerate()
        .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    if !digits_ok {
        return false;
    }
    let month = (b[5] - b'0') * 10 + (b[6] - b'0');
    let day = (b[8] - b'0') * 10 + (b[9] - b'0');
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

/// 파일 내용을 데이터 줄 목록으로 나눈다. 첫 줄(머리줄)은 뺀다.
// [튜토리얼 08 시작]
/// 각 줄은 원래 문자열을 빌려 쓰는 `&str`이라 복사가 없다.
/// 수명을 생략해 적었다. 풀어 쓰면 `fn data_lines<'a>(text: &'a str) -> Vec<&'a str>`:
/// 돌려주는 줄 조각은 text보다 오래 살 수 없다.
pub fn data_lines(text: &str) -> Vec<&str> {
// [튜토리얼 08 끝]
    let body = text.strip_suffix('\n').unwrap_or(text);
    body.split('\n')
        .skip(1)
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_line() {
        let c = parse_line("CLM1,실손,120000,2026-03-02,완료").unwrap();
        assert_eq!(c.product, Product::Medical);
        assert_eq!(c.amount, 120_000);
        assert_eq!(c.docs, Docs::Complete);
    }

    #[test]
    fn broken_lines() {
        let cases = [
            ("", 0),
            ("CLM1,실손,120000,2026-03-02", 0),
            ("CLM1,실손,120,000,2026-03-02,완료", 0),
            (",실손,1,2026-03-02,완료", 1),
            ("CLM1,생명,1,2026-03-02,완료", 2),
            ("CLM1,실손,약1,2026-03-02,완료", 3),
            ("CLM1,실손,-1,2026-03-02,완료", 3),
            ("CLM1,실손,+1,2026-03-02,완료", 3),
            ("CLM1,실손,1234567890123,2026-03-02,완료", 3),
            ("CLM1,실손,²,2026-03-02,완료", 3),
            ("CLM1,실손,1,2026-13-45,완료", 4),
            ("CLM1,실손,1,2026-3-2,완료", 4),
            ("CLM1,실손,1,2026-03-02,몰라", 5),
        ];
        for (line, kind) in cases {
            assert_eq!(parse_line(line).unwrap_err().kind(), kind, "{}", line);
        }
    }

    #[test]
    fn splits_lines_without_header() {
        assert_eq!(data_lines("h\na\nb\n"), vec!["a", "b"]);
        assert_eq!(data_lines("h\na\r\n\nb"), vec!["a", "", "b"]);
        assert!(data_lines("").is_empty());
    }
}
