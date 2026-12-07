use claims::comma;
use claims::model::{Claim, Docs, Product};

fn main() {
    // 01장: 아직 파일을 읽지 않는다. 청구 한 건을 손으로 만들어 출력해 본다.
    let claim = Claim {
        id: String::from("CLM00000001"),
        product: Product::Medical,
        amount: 120_000,
        received: String::from("2026-03-02"),
        docs: Docs::Complete,
    };
    println!(
        "{} | {} | {}원 | {} | 서류 {}",
        claim.id,
        claim.product.label(),
        comma(claim.amount),
        claim.received,
        claim.docs.label()
    );
}
