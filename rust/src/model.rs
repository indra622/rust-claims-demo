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

    /// 04장: 정밀 심사 기준 금액(원). 이 금액을 **넘으면** 정밀 심사로 보낸다.
    pub fn review_limit(self) -> u64 {
        match self {
            Product::Medical => 3_000_000,
            Product::Auto => 20_000_000,
            Product::Accident => 10_000_000,
            Product::Fire => 50_000_000,
        }
    }
}

/// 서류 상태.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// [튜토리얼 02 시작]
pub enum Docs {
    Complete, // 완료
    Missing,  // 누락
    Pending,  // 보완중 (서류를 더 받는 중)
}
// [튜토리얼 02 끝]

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
// [튜토리얼 02 시작]
pub struct Claim {
    pub id: String,
    pub product: Product,
    pub amount: u64,
    pub received: String, // 접수일 "YYYY-MM-DD"
    pub docs: Docs,
}
// [튜토리얼 02 끝]

// ---------------------------------------------------------------------------
// 03장: 상태 전이. 접수(Claim) -> 심사(review) -> 승인(ApprovedClaim) -> 지급(Payment)
// ---------------------------------------------------------------------------

// [튜토리얼 14 시작]
/// 심사를 통과한 청구. 필드가 비공개(pub 없음)라서 이 모듈 밖에서는
/// `Claim::review`를 거치지 않고는 만들 수 없다.
#[derive(Debug)]
pub struct ApprovedClaim {
    claim: Claim,
}
// [튜토리얼 14 끝]

/// 지급 영수증. 지급이 끝났다는 증거다.
#[derive(Debug, PartialEq, Eq)]
pub struct Payment {
    pub claim_id: String,
    pub amount: u64,
}

/// 심사 결과. 정해진 경우 중 하나다.
#[derive(Debug)]
pub enum Verdict {
    Approve(ApprovedClaim), // 지급해도 됨
    Reject(Claim),          // 반려 (서류 누락)
    Escalate(Claim),        // 04장: 정밀 심사 (금액이 기준 초과)
    // [장면 2] "보류" 상태. `cargo build --features demo-hold`로 켠다.
    // 처리하는 곳을 고치지 않았으므로 컴파일 오류 E0004가 나야 정상이다.
    #[cfg(feature = "demo-hold")]
    Hold(Claim), // 보류 (서류 보완중)
    // Hold(Claim), // [장면 2] 이 줄의 주석을 풀면 E0004 (처리하는 match 두 곳이 "보류"를 모름)
}

impl Claim {
    /// 심사. `self`를 받으므로 청구서가 이 함수로 **이동**한다.
    /// 심사가 끝나면 원래 변수로는 청구서를 쓸 수 없고, 결과(Verdict) 안에만 남는다.
    pub fn review(self) -> Verdict {
        if self.docs == Docs::Missing {
            return Verdict::Reject(self);
        }
        #[cfg(feature = "demo-hold")]
        if self.docs == Docs::Pending {
            return Verdict::Hold(self); // [장면 2] 서류 보완중이면 보류
        }
        if self.amount > self.product.review_limit() {
            return Verdict::Escalate(self);
        }
        Verdict::Approve(ApprovedClaim { claim: self })
    }
}

impl ApprovedClaim {
    pub fn claim(&self) -> &Claim {
        &self.claim
    }

    // [튜토리얼 04 시작]
    /// 지급. `self`를 받으므로 승인서가 소비된다.
    /// 같은 승인서로 두 번 지급하려 하면 "이미 이동한 값을 썼다"는 컴파일 오류(E0382)가 난다.
    pub fn pay(self) -> Payment {
        Payment {
            claim_id: self.claim.id,
            amount: self.claim.amount,
        }
    }
    // [튜토리얼 04 끝]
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

    fn claim(amount: u64, docs: Docs) -> Claim {
        Claim {
            id: String::from("CLM1"),
            product: Product::Medical,
            amount,
            received: String::from("2026-03-02"),
            docs,
        }
    }

    // [튜토리얼 14 시작]
    #[test]
    fn missing_docs_are_rejected() {
        assert!(matches!(claim(1000, Docs::Missing).review(), Verdict::Reject(_)));
    }
    // [튜토리얼 14 끝]

    #[test]
    fn large_amount_goes_to_review() {
        assert!(matches!(claim(3_000_000, Docs::Complete).review(), Verdict::Approve(_)));
        assert!(matches!(claim(3_000_001, Docs::Complete).review(), Verdict::Escalate(_)));
        // 서류 누락이 금액보다 먼저다
        assert!(matches!(claim(9_000_000, Docs::Missing).review(), Verdict::Reject(_)));
    }

    #[test]
    fn approved_claim_pays_once() {
        match claim(1000, Docs::Complete).review() {
            Verdict::Approve(approved) => {
                let payment = approved.pay();
                assert_eq!(payment.amount, 1000);
                // approved.pay(); // 이 줄을 풀면 E0382: use of moved value
            }
            other => panic!("승인이어야 함: {:?}", other),
        }
    }
}
