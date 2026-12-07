//! 대시보드와 속도 측정 화면 아래의 안내 패널 문구.
//! "지금 일어나는 일 / Rust / Python"을 보여 준다. Python 판(python/claims/guide.py)도 같은 문구를 쓴다.
//! 튜토리얼(t) 문구는 여기가 아니라 concepts/steps.txt에 있다.

pub struct Guide {
    pub title: &'static str,
    pub now: &'static str,
    pub rust: &'static str,
    pub python: &'static str,
}

/// 대시보드: 파일을 읽는 중.
pub const DASH_READING: Guide = Guide {
    title: "데이터 읽기",
    now: "CSV 파일 전체를 메모리로 읽고 줄 단위로 나눕니다. 첫 줄(머리줄: 칸 이름 줄)은 뺍니다.",
    rust: "read_to_string은 Result(성공 또는 실패)를 돌려줍니다. 줄 목록 Vec<&str>은 원문을 빌린 조각이라 줄을 복사하지 않습니다.",
    python: "open().read()가 실패하면 예외가 납니다. split()은 줄마다 새 문자열 객체를 만듭니다.",
};

/// 대시보드: 스레드가 처리하는 중.
pub const DASH_RUNNING: Guide = Guide {
    title: "병렬 처리",
    now: "스레드(동시에 도는 작업 흐름) 여러 개가 줄을 나눠 처리합니다.",
    rust: "thread::scope 안의 스레드는 줄 목록을 빌려 읽고 각자 자기 집계표에 씁니다. 공유 값을 잠금 없이 고치면 컴파일 오류(E0499).",
    python: "GIL(한 번에 한 스레드만 Python 코드를 돌리게 하는 잠금) 때문에 순수 계산은 스레드를 늘려도 거의 그대로입니다. free-threaded 빌드는 예외.",
};

/// 대시보드: 처리가 끝남.
pub const DASH_DONE: Guide = Guide {
    title: "집계",
    now: "스레드별 집계표를 더해 최종 결과를 만듭니다. 합계를 맞춰 빠진 청구가 없는지 봅니다.",
    rust: "스레드가 돌려준 집계표는 join(끝나길 기다려 결과 받기)한 쪽으로 소유권이 넘어옵니다. 공유하지 않고 넘겨받습니다.",
    python: "구조는 같지만 \"자기 칸에만 쓴다\"는 약속은 사람이 지킵니다. 어겨도 실행은 됩니다.",
};

/// 속도 측정 화면 문구 (hyperfine이 있을 때). 칸 이름은 그대로 "지금 / Rust / Python"이다.
pub const MEASURE: Guide = Guide {
    title: "hyperfine 측정",
    now: "hyperfine(명령의 실행 시간을 재는 도구)이 명령마다 1번 미리 돌려 버리고(warmup: 첫 실행은 파일을 디스크에서 읽느라 느림), 5번 더 돌려 평균과 표준편차(흔들림 폭)를 냅니다.",
    rust: "막대는 프로세스 시작 + 파일 읽기 + 처리를 더한 전체 시간입니다.",
    python: "GIL 때문에 스레드를 늘려도 그대로입니다. 순수 Python 반복문 기준입니다. pandas 같은 라이브러리를 쓰면 차이가 줄어듭니다.",
};

/// 속도 측정 화면 문구 (hyperfine이 없어 자체 bench로 대신할 때).
pub const MEASURE_FALLBACK: Guide = Guide {
    title: "자체 bench 측정 (hyperfine 없음)",
    now: "hyperfine을 찾지 못해 bench 명령을 직접 돌립니다. 1번은 버리고 5번 더 돌려 평균과 표준편차(흔들림 폭)를 냅니다.",
    rust: "막대는 bench가 스스로 잰 파일 읽기 + 처리 시간입니다. 프로세스 시작 시간은 빠집니다.",
    python: "GIL 때문에 스레드를 늘려도 그대로입니다. 순수 Python 반복문 기준입니다. pandas 같은 라이브러리를 쓰면 차이가 줄어듭니다.",
};

/// 대시보드 맨 위 "이 앱이 하는 일" 칸. (꼬리표, 내용). Python 판(guide.py INTRO)도 같은 문구를 쓴다.
/// 세로 40줄 이상일 때만 보인다(그보다 작으면 다른 칸이 밀리므로 숨김).
pub const INTRO: [(&str, &str); 4] = [
    ("하는 일", "보험 청구 목록(CSV)을 한 줄씩 읽어 지급, 반려, 정밀 심사, 오류로 나누고, 건수와 지급 총액을 셉니다."),
    ("CSV 한 줄", "청구번호,상품,금액(원),접수일,서류 상태. 예: CLM00000001,자동차,974940,2026-04-25,완료"),
    ("규칙", "위에서부터 차례로 봅니다. 줄이 깨졌으면 오류. 서류가 누락이면 반려. 금액이 상품별 기준(실손 300만, 자동차 2,000만, 상해 1,000만, 화재 5,000만 원)을 넘으면 정밀 심사. 나머지는 지급."),
    ("두 구현", "Rust 판과 Python 판이 같은 일을 하고, 결과도 똑같습니다(bench의 RESULT 줄로 확인). v를 누르면 줄마다 판정을 봅니다."),
];
