//! 튜토리얼: Rust 개념 14단계. (Python 판 python/claims/tutorial.py와 같은 일을 한다)
//!
//! - 단계 내용(제목, 설명, 직접 해 보기)은 concepts/steps.txt에서 읽는다. 두 앱이 같은 파일을 쓴다.
//! - 코드 조각은 실제 소스의 표시 주석 "[튜토리얼 NN 시작]" ~ "[튜토리얼 NN 끝]" 사이를 보여 준다.
//!   소스를 빌드할 때 include_str!로 함께 넣으므로, 소스를 고치면 화면의 코드도 같이 바뀐다.
//! - "청구 한 건 따라가기"는 시드 42 데이터 10번 줄 청구 하나를 실제 함수에 넣어 나온 값을 보여 준다.

use std::sync::{Mutex, OnceLock};

use crate::comma;
use crate::model::{Claim, Docs, Payment, Product, Verdict};
use crate::parallel::{keep_last, run_parallel, Progress};
use crate::parse::{data_lines, parse_line};
use crate::process::{process_lines, Tally};

pub const TRACKED_ID: &str = "CLM00000009";
/// 따라가는 청구: 시드 42 데이터 10번 줄.
pub const TRACKED: &str = "CLM00000009,실손,185300,2026-03-25,완료";
pub const BROKEN_LINE_NO: usize = 9804;
/// 시드 42 데이터 9804번 줄 (금액 앞에 "약"이 붙은 깨진 줄).
pub const BROKEN: &str = "CLM00009803,상해,약216220,2026-01-18,완료";
/// 머리줄 + 시드 42 데이터 앞 12줄.
pub const SAMPLE: &str = include_str!("../../concepts/sample.csv");

const STEPS_TXT: &str = include_str!("../../concepts/steps.txt");

/// 화면에 보여 줄 소스. (경로, 내용) 쌍.
const RUST_SOURCES: [(&str, &str); 5] = [
    ("rust/src/model.rs", include_str!("model.rs")),
    ("rust/src/parse.rs", include_str!("parse.rs")),
    ("rust/src/process.rs", include_str!("process.rs")),
    ("rust/src/parallel.rs", include_str!("parallel.rs")),
    ("rust/src/tui.rs", include_str!("tui.rs")),
];
const PYTHON_SOURCES: [(&str, &str); 5] = [
    ("python/claims/model.py", include_str!("../../python/claims/model.py")),
    ("python/claims/parse.py", include_str!("../../python/claims/parse.py")),
    ("python/claims/process.py", include_str!("../../python/claims/process.py")),
    ("python/claims/parallel.py", include_str!("../../python/claims/parallel.py")),
    ("python/claims/tui.py", include_str!("../../python/claims/tui.py")),
];
/// 14단계의 테스트 수를 세려고 넣는 나머지 소스.
const OTHER_SOURCES: [&str; 9] = [
    include_str!("bacon.rs"),
    include_str!("bench_runner.rs"),
    include_str!("lib.rs"),
    include_str!("main.rs"),
    include_str!("measure.rs"),
    include_str!("guide.rs"),
    include_str!("tutorial.rs"),
    include_str!("tutorial_view.rs"),
    include_str!("viewer.rs"),
];

/// 저장한 직접 해 보기 결과: (단계 번호, Rust cargo check 출력, Python 실수 파일, Python 실행 출력).
macro_rules! tryit {
    ($($n:literal),*) => {
        [$((
            $n,
            include_str!(concat!("../../concepts/tryit/", $n, "-rust.txt")),
            include_str!(concat!("../../concepts/tryit/", $n, ".py")),
            include_str!(concat!("../../concepts/tryit/", $n, "-python.txt")),
        )),*]
    };
}
const TRYIT: [(&str, &str, &str, &str); 14] =
    tryit!("01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14");

/// 스터디에서 언제 배웠는지(주차).
pub fn level_label(level: &str) -> &'static str {
    match level {
        "1주차" => "스터디 1주차에 배운 것",
        "3주차" => "스터디 3주차에 배운 것",
        "4주차" => "스터디 4주차에 배운 것",
        "배운것" => "스터디 2주차까지 배운 것",
        "일부" => "2주차에 일부 배움 + 미리보기",
        _ => "앞으로 배울 것 미리보기",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mistake {
    /// 한 줄 바꾸기: 파일, 원래 줄, 바꿀 줄
    Patch { path: String, old: String, new: String },
    /// cargo feature 켜기
    Feature(String),
}

#[derive(Debug, Clone, Default)]
pub struct Step {
    pub number: String,
    pub title: String,
    pub level: String,
    pub explain: Vec<String>,
    /// 같은 실수를 Rust에서 하면 / Python에서 하면
    pub rust_vs: Contrast,
    pub python_vs: Contrast,
    /// Python에서 이 실수를 일부 막는 수단 (없으면 빈 문자열)
    pub note: String,
    /// 코드 나란히 보기에서 같은 높이에 둘 줄 (차이 줄은 강조)
    pub pairs: Vec<Pair>,
    pub rust_mistake: Option<Mistake>,
    pub python_mistake: Option<String>,
}

pub fn parse_steps(text: &str) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(head) = line.strip_prefix("== ") {
            let (number, title) = head.split_once('|').expect("== 번호 | 제목");
            steps.push(Step {
                number: number.trim().to_string(),
                title: title.trim().to_string(),
                ..Step::default()
            });
            continue;
        }
        let (key, value) = line.split_once(':').expect("열쇠: 값");
        let value = value.trim();
        let step = steps.last_mut().expect("단계 머리줄(==)이 먼저 나와야 함");
        match key.trim() {
            "배움" => step.level = value.to_string(),
            "설명" => step.explain.push(value.to_string()),
            "러스트대비" => step.rust_vs = Contrast::parse(value),
            "파이썬대비" => step.python_vs = Contrast::parse(value),
            "보완" => step.note = value.to_string(),
            "짝" | "차이" => step.pairs.push(Pair::parse(value, key.trim() == "차이")),
            "러스트실수" => {
                let parts: Vec<&str> = value.split(" | ").map(str::trim).collect(); // 코드 속 |n|과 헷갈리지 않게
                step.rust_mistake = Some(match parts.as_slice() {
                    ["기능", feature] => Mistake::Feature(feature.to_string()),
                    ["바꾸기", path, old, new] => Mistake::Patch {
                        path: path.to_string(),
                        old: old.to_string(),
                        new: new.to_string(),
                    },
                    _ => panic!("steps.txt 러스트실수 형식이 틀림: {}", value),
                });
            }
            "파이썬실수" => step.python_mistake = Some(value.to_string()),
            "비교" => {}
            other => panic!("steps.txt: 모르는 열쇠 {}", other),
        }
    }
    steps
}

/// 모든 단계. 처음 한 번만 읽는다.
pub fn steps() -> &'static [Step] {
    static STEPS: OnceLock<Vec<Step>> = OnceLock::new();
    STEPS.get_or_init(|| parse_steps(STEPS_TXT))
}

// ---- 코드 조각 ---------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    pub path: &'static str,
    /// 첫 코드 줄 번호 (1부터)
    pub start: usize,
    /// 공통 들여쓰기를 걷어 낸 줄들
    pub lines: Vec<String>,
}

fn regions_in(path: &'static str, text: &str, number: &str) -> Vec<Region> {
    let start_mark = format!("[튜토리얼 {} 시작]", number);
    let end_mark = format!("[튜토리얼 {} 끝]", number);
    let mut out = Vec::new();
    let mut current: Option<(usize, Vec<&str>)> = None;
    for (i, line) in text.lines().enumerate() {
        if line.contains(&start_mark) {
            current = Some((i + 2, Vec::new()));
        } else if line.contains(&end_mark) {
            let (start, lines) = current.take().unwrap_or_else(|| panic!("{}:{}: 시작 없이 끝", path, i + 1));
            out.push(Region { path, start, lines: dedent(&lines) });
        } else if let Some((_, lines)) = current.as_mut() {
            assert!(!line.contains("[튜토리얼 "), "{}:{}: 구간 안에 다른 표시가 있음", path, i + 1);
            lines.push(line);
        }
    }
    assert!(current.is_none(), "{}: {} 끝 표시가 없음", path, number);
    out
}

fn dedent(lines: &[&str]) -> Vec<String> {
    let cut = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    lines.iter().map(|l| l.get(cut..).unwrap_or("").to_string()).collect()
}

/// 그 단계의 코드 조각. rust가 true면 Rust 소스, 아니면 Python 소스에서 찾는다.
pub fn snippet(number: &str, rust: bool) -> Vec<Region> {
    let sources = if rust { &RUST_SOURCES } else { &PYTHON_SOURCES };
    sources.iter().flat_map(|(path, text)| regions_in(path, text, number)).collect()
}

/// 화면 제목용: rust/src/model.rs:80-88 (여러 곳이면 "외 N곳").
pub fn region_label(regions: &[Region]) -> String {
    match regions.first() {
        None => String::from("(조각 없음)"),
        Some(r) => {
            let label = format!("{}:{}-{}", r.path, r.start, r.start + r.lines.len() - 1);
            if regions.len() == 1 {
                label
            } else {
                format!("{} 외 {}곳", label, regions.len() - 1)
            }
        }
    }
}

/// 저장한 직접 해 보기 결과: (Rust cargo check 출력, Python 실수 줄들, Python 실행 출력).
pub fn tryit(number: &str) -> Option<(&'static str, Vec<&'static str>, &'static str)> {
    TRYIT.iter().find(|t| t.0 == number).map(|(_, rust, script, python)| {
        let mistakes = script.lines().filter(|l| l.contains("# ←")).map(str::trim).collect();
        (*rust, mistakes, *python)
    })
}

// ---- 청구 한 건 따라가기 (Rust 판의 실제 값) -----------------------------------

fn tracked_claim() -> Claim {
    parse_line(TRACKED).expect("따라가는 청구는 정상 줄이다")
}

fn tracked_payment() -> Payment {
    match tracked_claim().review() {
        Verdict::Approve(approved) => approved.pay(),
        other => panic!("따라가는 청구는 승인되어야 함: {:?}", other),
    }
}

/// 조각이 원래 문자열의 몇 번째 바이트부터인지. 같은 메모리를 가리키는지 보여 주려고 주소 차이를 쓴다.
fn offset(whole: &str, part: &str) -> usize {
    part.as_ptr() as usize - whole.as_ptr() as usize
}

fn arm_name(verdict: &Verdict) -> &'static str {
    match verdict {
        Verdict::Approve(_) => "Verdict::Approve -> 지급",
        Verdict::Reject(_) => "Verdict::Reject -> 반려",
        Verdict::Escalate(_) => "Verdict::Escalate -> 정밀 심사",
    }
}

/// 그 단계에서 따라가는 청구(CLM00000009)가 어떻게 바뀌는지, 실제 함수를 불러 나온 값.
pub fn track(number: &str) -> Vec<String> {
    match number {
        "01" => {
            let line: &str = TRACKED;
            let claim = tracked_claim();
            let mut tally = Tally::default();
            let before = tally.paid_total;
            tally.record_payment(&tracked_payment());
            vec![
                format!("let line: &str = \"{}\"", line),
                format!("let claim = parse_line(line)  ->  claim.amount: u64 = {}", claim.amount),
                format!("let mut tally = Tally::default()  ->  tally.paid_total = {}", before),
                format!("tally.record_payment(..) 뒤 tally.paid_total = {} (mut라서 고칠 수 있음)", tally.paid_total),
            ]
        }
        "02" => {
            let c = tracked_claim();
            vec![
                format!("Claim {{ id: {:?}, product: Product::{:?} ({:?}), amount: {},", c.id, c.product, c.product.label(), c.amount),
                format!("        received: {:?}, docs: Docs::{:?} ({:?}) }}", c.received, c.docs, c.docs.label()),
                format!(
                    "크기: Claim {}바이트, Product {}바이트, Docs {}바이트 (enum은 경우 번호만 저장)",
                    std::mem::size_of::<Claim>(),
                    std::mem::size_of::<Product>(),
                    std::mem::size_of::<Docs>()
                ),
            ]
        }
        "03" => [(10, TRACKED), (9, "CLM00000008,실손,155530,2026-02-10,누락")]
            .iter()
            .map(|(line_no, line)| {
                let c = parse_line(line).expect("정상 줄");
                let (id, docs) = (c.id.clone(), c.docs.label());
                format!("{}번 줄 {} 서류 {}: review() -> {}", line_no, id, docs, arm_name(&c.review()))
            })
            .collect(),
        "04" => {
            let claim = tracked_claim();
            let verdict = claim.review(); // claim은 여기서 review 안으로 이동
            let Verdict::Approve(approved) = verdict else { return vec![] };
            let payment = approved.pay(); // approved는 여기서 pay 안으로 이동
            vec![
                String::from("let verdict = claim.review();   // claim은 이동함. 이 뒤로 claim을 쓰면 E0382"),
                String::from("Verdict::Approve(approved)      // 승인서 approved가 새 주인"),
                format!("let payment = approved.pay();   // -> {:?}", payment),
                String::from("approved는 pay 안으로 이동해 사라짐. 또 pay()를 부르면 E0382"),
            ]
        }
        "05" => {
            let payment = tracked_payment();
            let amount = payment.amount; // u64는 Copy: payment.amount도 그대로 남는다
            let copy = payment.claim_id.clone(); // String은 clone하면 힙에 새로 복사한다
            vec![
                format!("let amount = payment.amount;  ->  amount = {}, payment.amount = {} (둘 다 씀)", amount, payment.amount),
                format!("let copy = payment.claim_id.clone();  ->  copy = {:?} ({}바이트 새로 복사)", copy, copy.len()),
                format!("같은 메모리인가: {} (원본과 복사본이 따로 있음)", copy.as_ptr() == payment.claim_id.as_ptr()),
            ]
        }
        "06" => {
            let payment = tracked_payment();
            let mut tally = Tally::default();
            tally.record_payment(&payment); // &mut tally, &payment
            let mut total = Tally::default();
            total.merge(&tally);
            vec![
                format!("tally.record_payment(&payment)  ->  paid {}, paid_total {}", tally.paid, comma(tally.paid_total)),
                format!("payment는 빌려줬다가 돌려받음: {:?}", payment),
                format!("total.merge(&tally)  ->  total.paid_total {}, tally.paid_total {}", comma(total.paid_total), comma(tally.paid_total)),
            ]
        }
        "07" => {
            let line = TRACKED;
            let fields: Vec<&str> = line.split(',').collect();
            let claim = tracked_claim();
            let span = |k: usize| format!("{}..{}", offset(line, fields[k]), offset(line, fields[k]) + fields[k].len());
            vec![
                format!("fields[0] = {:?}: line의 {}바이트를 가리킴 (복사 없음)", fields[0], span(0)),
                format!("fields[2] = {:?}: line의 {}바이트를 가리킴 (복사 없음)", fields[2], span(2)),
                format!("claim.id는 to_string()으로 만든 새 String. 같은 메모리인가: {}", claim.id.as_ptr() == fields[0].as_ptr()),
            ]
        }
        "08" => {
            let text = String::from(SAMPLE);
            let lines = data_lines(&text);
            let at = offset(&text, lines[8]);
            vec![
                format!("let text = sample.csv 내용 ({}바이트, 머리줄 + 12줄)", text.len()),
                format!("let lines = data_lines(&text)  ->  {}줄, lines[8] = {:?}", lines.len(), lines[8]),
                format!("lines[8]은 text의 {}..{}바이트를 빌림. lines를 다 쓴 뒤에야 text를 버릴 수 있음", at, at + lines[8].len()),
            ]
        }
        "09" => vec![
            format!("parse_line(10번 줄) -> Ok(Claim {{ id: {:?}, .. }})", tracked_claim().id),
            format!("parse_line({}번 줄) -> Err({:?})", BROKEN_LINE_NO, parse_line(BROKEN).unwrap_err()),
            format!(
                "Product::from_label(\"실손\") -> {:?}, Product::from_label(\"생명\") -> {:?}",
                Product::from_label("실손"),
                Product::from_label("생명")
            ),
        ],
        "10" => {
            let e = parse_line(BROKEN).unwrap_err();
            let mut numbers = vec![1, 2, 3];
            let mut words = vec!["가", "나", "다"];
            keep_last(&mut numbers, 2);
            keep_last(&mut words, 2);
            vec![
                format!("format!(\"{{}}번 줄: {{}}\", {}, e) -> {}번 줄: {}", BROKEN_LINE_NO, BROKEN_LINE_NO, e),
                format!("format!(\"{{:?}}\", payment) -> {:?}  (Debug 트레이트, derive로 만듦)", tracked_payment()),
                format!("keep_last(&mut [1,2,3], 2) -> {:?},  keep_last(&mut [\"가\",\"나\",\"다\"], 2) -> {:?}", numbers, words),
            ]
        }
        "11" => {
            let mut tally = Tally::default();
            process_lines(&[TRACKED, BROKEN], 10, &mut tally, &mut Vec::new(), 5);
            vec![
                format!("process_lines([10번 줄, {}번 줄]) -> errors {:?}", BROKEN_LINE_NO, tally.errors),
                format!("error_total() = errors.iter().sum() = {}", tally.error_total()),
                format!("result_line() -> {}", tally.result_line()),
            ]
        }
        "12" => {
            let lines = data_lines(SAMPLE);
            let result = run_parallel(&lines, 2, &Progress::new(2));
            let index = lines.iter().position(|l| *l == TRACKED).unwrap_or(0);
            let chunk = lines.len().div_ceil(2);
            vec![
                format!("run_parallel(sample 12줄, 스레드 2) -> 스레드별 줄 수 {:?}", result.per_thread),
                format!("{}(lines[{}])는 스레드 #{}가 처리, 그 스레드의 집계표에 185,300원", TRACKED_ID, index, index / chunk + 1),
                format!("join으로 돌려받아 합친 지급 총액 {}원", comma(result.tally.paid_total)),
            ]
        }
        "13" => {
            let recent: Mutex<Vec<String>> = Mutex::new(Vec::new());
            let list = recent.lock().expect("잠금이 오염됨");
            let while_held = recent.try_lock().is_ok();
            drop(list); // list가 사라지며 잠금이 풀린다 (범위 끝에서도 같은 일이 일어난다)
            let after = recent.try_lock().is_ok();
            vec![
                format!("let list = recent.lock();  잡고 있는 동안 다른 쪽 try_lock() 성공? {}", while_held),
                format!("list가 사라진 뒤(drop) try_lock() 성공? {}", after),
                String::from("TerminalGuard도 같은 방식: run_app이 끝나면 drop이 불려 터미널을 되돌림"),
            ]
        }
        "14" => {
            let count: usize = RUST_SOURCES
                .iter()
                .map(|(_, text)| *text)
                .chain(OTHER_SOURCES)
                .map(|text| text.lines().filter(|l| l.trim() == "#[test]").count())
                .sum();
            vec![
                format!("tracked_claim().review() -> {}: 승인서는 review()에서만 나옴", arm_name(&tracked_claim().review())),
                format!("rust/src 의 #[test] 함수 {}개: cd rust && cargo test", count),
            ]
        }
        _ => Vec::new(),
    }
}

// ---- Rust와 Python 대비 ----------------------------------------------------------

/// 실수를 언제 알게 되나. steps.txt는 이 중 하나만 쓴다.
pub const WHEN: [&str; 4] = ["컴파일 때", "실행 중 오류", "모른 채 지나감", "해당 없음"];

#[derive(Debug, Clone, Default)]
pub struct Contrast {
    /// 언제 알게 되나 (WHEN 중 하나)
    pub when: String,
    /// 누가 막아 주나 (비면 해당 없음)
    pub who: String,
    pub text: String,
}

impl Contrast {
    fn parse(value: &str) -> Contrast {
        let parts: Vec<&str> = value.split(" | ").map(str::trim).collect();
        match parts.as_slice() {
            [when, who, text] => Contrast { when: when.to_string(), who: who.to_string(), text: text.to_string() },
            _ => panic!("steps.txt 대비 형식이 틀림(언제 | 누가 | 문장): {}", value),
        }
    }

    /// 화면에 보이는 한 줄: "(컴파일 때, 컴파일러) 문장"
    pub fn line(&self) -> String {
        if self.who.is_empty() {
            format!("({}) {}", self.when, self.text)
        } else {
            format!("({}, {}) {}", self.when, self.who, self.text)
        }
    }
}

/// 코드 나란히 보기의 짝. 각 쪽은 그 단계 코드 조각에서 딱 한 줄에 들어 있는 글자다. None이면 그쪽은 없음("-").
#[derive(Debug, Clone, Default)]
pub struct Pair {
    pub rust: Option<String>,
    pub python: Option<String>,
    pub highlight: bool,
}

impl Pair {
    fn parse(value: &str, highlight: bool) -> Pair {
        let side = |s: &str| if s == "-" { None } else { Some(s.to_string()) };
        match value.split(" | ").map(str::trim).collect::<Vec<_>>().as_slice() {
            [rust, python] => Pair { rust: side(rust), python: side(python), highlight },
            _ => panic!("steps.txt 짝/차이 형식이 틀림(Rust | Python): {}", value),
        }
    }
}

/// 코드 칸의 한 줄: 구간 사이 구분 줄 또는 코드 줄.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// 두 번째 구간부터 앞에 붙는 "⋮ 경로:줄"
    Gap(String),
    /// (줄 번호, 코드)
    Code(usize, String),
}

pub fn items(regions: &[Region]) -> Vec<Item> {
    let mut out = Vec::new();
    for (k, r) in regions.iter().enumerate() {
        if k > 0 {
            out.push(Item::Gap(format!("{}:{}", r.path, r.start)));
        }
        out.extend(r.lines.iter().enumerate().map(|(j, l)| Item::Code(r.start + j, l.clone())));
    }
    out
}

/// 글자 조각이 들어 있는 코드 줄의 자리. 딱 한 줄이어야 한다.
fn find_one(items: &[Item], probe: &str) -> Result<usize, String> {
    let hits: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, it)| matches!(it, Item::Code(_, text) if text.contains(probe)))
        .map(|(i, _)| i)
        .collect();
    match hits.as_slice() {
        [one] => Ok(*one),
        _ => Err(format!("'{}'가 든 줄이 {}개 (1개여야 함)", probe, hits.len())),
    }
}

/// 짝 하나의 줄 자리: (Rust 자리, Python 자리, 강조). 없는 쪽은 None.
pub type Anchor = (Option<usize>, Option<usize>, bool);

/// 짝을 줄 자리로 바꾼다. 두 쪽 다 있는 짝은 위에서 아래 순서여야 한다.
pub fn anchors(step: &Step) -> Result<Vec<Anchor>, String> {
    let rust = items(&snippet(&step.number, true));
    let python = items(&snippet(&step.number, false));
    let mut out = Vec::new();
    let (mut last_r, mut last_p) = (None, None);
    for pair in &step.pairs {
        let r = pair.rust.as_deref().map(|p| find_one(&rust, p)).transpose()?;
        let p = pair.python.as_deref().map(|p| find_one(&python, p)).transpose()?;
        if let (Some(r), Some(p)) = (r, p) {
            if last_r.is_some_and(|l| r <= l) || last_p.is_some_and(|l| p <= l) {
                return Err(format!("{}단계: 짝 '{:?}'의 순서가 앞 짝보다 위", step.number, pair.rust));
            }
            last_r = Some(r);
            last_p = Some(p);
        }
        out.push((r, p, pair.highlight));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrasts_pairs_and_notes_are_well_formed() {
        for step in steps() {
            for c in [&step.rust_vs, &step.python_vs] {
                assert!(WHEN.contains(&c.when.as_str()), "{}: 언제 '{}'", step.number, c.when);
                assert!(!c.text.is_empty(), "{}: 대비 문장", step.number);
            }
            assert_eq!(step.rust_vs.when, "컴파일 때", "{}", step.number);
            assert!(!step.pairs.is_empty(), "{}: 짝이 없음", step.number);
            assert!(step.pairs.iter().any(|p| p.highlight), "{}: 강조할 차이 줄이 없음", step.number);
            if let Err(e) = anchors(step) {
                panic!("{}: {}", step.number, e);
            }
        }
    }

    #[test]
    fn every_step_has_code_in_both_languages() {
        let steps = steps();
        assert_eq!(steps.len(), 14);
        for (i, step) in steps.iter().enumerate() {
            assert_eq!(step.number, format!("{:02}", i + 1));
            assert!((2..=3).contains(&step.explain.len()), "{} 설명 줄 수", step.number);
            for rust in [true, false] {
                let regions = snippet(&step.number, rust);
                let lines: usize = regions.iter().map(|r| r.lines.len()).sum();
                assert!((5..=12).contains(&lines), "{} rust={} 코드 {}줄 (5~12줄이어야 함)", step.number, rust, lines);
            }
            assert!(!track(&step.number).is_empty(), "{} 따라가기 값", step.number);
        }
    }

    #[test]
    fn region_line_numbers_point_at_the_source() {
        // 화면에 보이는 줄 번호의 줄이 실제 소스의 그 줄과 같아야 한다.
        for step in steps() {
            for (path, text) in RUST_SOURCES.iter().chain(PYTHON_SOURCES.iter()) {
                let source: Vec<&str> = text.lines().collect();
                for r in regions_in(path, text, &step.number) {
                    for (k, line) in r.lines.iter().enumerate() {
                        assert!(source[r.start - 1 + k].ends_with(line.as_str()), "{}:{}", path, r.start + k);
                    }
                }
            }
        }
    }

    #[test]
    fn mistakes_point_at_existing_lines() {
        for step in steps() {
            if let Some(Mistake::Patch { path, old, .. }) = &step.rust_mistake {
                let (_, text) = RUST_SOURCES
                    .iter()
                    .chain(std::iter::once(&("rust/src/main.rs", include_str!("main.rs"))))
                    .find(|(p, _)| p == path)
                    .unwrap_or_else(|| panic!("{}: 화면 소스 목록에 없는 파일 {}", step.number, path));
                let hits = text.lines().filter(|l| l.trim() == old).count();
                assert_eq!(hits, 1, "{}: {}에서 원래 줄 '{}'를 {}개 찾음", step.number, path, old, hits);
            }
            let (rust, mistakes, python) = tryit(&step.number).expect("저장한 결과");
            assert!(rust.contains("error["), "{}: 저장한 Rust 출력에 에러가 없음", step.number);
            assert!(!mistakes.is_empty() && !python.is_empty(), "{}: Python 실수 표시", step.number);
        }
    }

    #[test]
    fn tracked_values_match_saved_file() {
        // 문서(tutorial/)가 이 파일에서 Rust 쪽 "따라가기" 값을 가져간다. 값이 바뀌면 다시 저장:
        //   UPDATE_TRACK=1 cargo test tracked_values
        let mut text = String::from("# Rust 앱 튜토리얼의 \"청구 한 건 따라가기\" 값 (cargo test가 확인, tools/tutorial_docs.py가 읽음)\n");
        for s in steps() {
            text.push_str(&format!("== {}\n", s.number));
            for line in track(&s.number) {
                text.push_str(&line);
                text.push('\n');
            }
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../concepts/track-rust.txt");
        if std::env::var_os("UPDATE_TRACK").is_some() {
            std::fs::write(path, &text).expect("저장");
        }
        let saved = std::fs::read_to_string(path).unwrap_or_default();
        assert_eq!(saved, text, "값이 바뀜. UPDATE_TRACK=1 cargo test tracked_values 로 다시 저장");
    }

    #[test]
    fn sample_and_tracked_claim_come_from_seed_42_data() {
        // 데이터 생성기와 같은지는 python/tests/test_tutorial.py가 data/gen.py를 돌려 확인한다.
        let lines = data_lines(SAMPLE);
        assert_eq!(lines.len(), 12);
        assert_eq!(lines[8], TRACKED);
        assert!(TRACKED.starts_with(TRACKED_ID));
        assert!(parse_line(BROKEN).is_err());
    }
}
