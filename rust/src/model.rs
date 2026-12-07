//! 청구 한 건을 타입으로 표현한다. (01장)

/// 상품 종류. 이 넷 중 하나만 될 수 있다.
/// Python의 문자열("실손")과 달리 오타가 나면 컴파일러가 막는다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Product {
    Medical,  // 실손
    Auto,     // 자동차
    Accident, // 상해
    Fire,     // 화재
}

impl Product {
    /// CSV에 적힌 한국어 이름을 Product로 바꾼다. 모르는 이름이면 None.
    pub fn from_label(text: &str) -> Option<Product> {
        match text {
            "실손" => Some(Product::Medical),
            "자동차" => Some(Product::Auto),
            "상해" => Some(Product::Accident),
            "화재" => Some(Product::Fire),
            _ => None,
        }
    }

    /// 화면에 보여 줄 이름. `&'static str`은 "프로그램에 박혀 있는 고정 문자열"로 읽으면 된다.
    pub fn label(self) -> &'static str {
        match self {
            Product::Medical => "실손",
            Product::Auto => "자동차",
            Product::Accident => "상해",
            Product::Fire => "화재",
        }
    }
}

/// 서류 상태.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Docs {
    Complete, // 완료
    Missing,  // 누락
    Pending,  // 보완중 (서류를 더 받는 중)
}

impl Docs {
    pub fn from_label(text: &str) -> Option<Docs> {
        match text {
            "완료" => Some(Docs::Complete),
            "누락" => Some(Docs::Missing),
            "보완중" => Some(Docs::Pending),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Docs::Complete => "완료",
            Docs::Missing => "누락",
            Docs::Pending => "보완중",
        }
    }
}

/// 접수된 청구 한 건.
/// 금액은 원 단위 정수(u64)로 둔다. 부동소수(f64)를 쓰면 합계에 오차가 생길 수 있다.
/// Clone을 일부러 붙이지 않았다. 청구서는 복사하지 않고 "넘겨주는" 물건이다.
#[derive(Debug, PartialEq, Eq)]
pub struct Claim {
    pub id: String,
    pub product: Product,
    pub amount: u64,
    pub received: String, // 접수일 "YYYY-MM-DD"
    pub docs: Docs,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_label_round_trip() {
        for p in [Product::Medical, Product::Auto, Product::Accident, Product::Fire] {
            assert_eq!(Product::from_label(p.label()), Some(p));
        }
        assert_eq!(Product::from_label("생명"), None);
    }

    #[test]
    fn docs_label_round_trip() {
        for d in [Docs::Complete, Docs::Missing, Docs::Pending] {
            assert_eq!(Docs::from_label(d.label()), Some(d));
        }
        assert_eq!(Docs::from_label(""), None);
    }
}
