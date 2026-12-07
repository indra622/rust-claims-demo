//! 안내 패널 문구. (06장)
//! 튜토리얼 단계마다 "지금 일어나는 일 / 여기서 쓰인 Rust 개념 / Python에서는"을 보여 준다.
//! Python 판(python/claims/guide.py)도 같은 단계에서 대응 문구를 보여 준다.

pub struct Guide {
    pub title: &'static str,
    pub now: &'static str,
    pub rust: &'static str,
    pub python: &'static str,
}

pub const STEPS: [Guide; 5] = [
    Guide {
        title: "데이터 읽기",
        now: "CSV 파일 전체를 메모리로 읽고 줄 단위로 나눕니다. 첫 줄(머리줄)은 뺍니다.",
        rust: "read_to_string은 Result를 돌려줍니다. 줄 목록 Vec<&str>은 원래 문자열을 빌린 조각이라 줄을 복사하지 않습니다.",
        python: "open().read()가 실패하면 예외가 납니다. split()은 줄마다 새 문자열 객체를 만듭니다.",
    },
    Guide {
        title: "상태 전이",
        now: "앞쪽 청구 몇 건을 접수 -> 심사 -> 지급, 반려, 정밀 심사로 보냅니다.",
        rust: "review(self), pay(self)는 값을 가져갑니다(이동). 같은 승인서로 pay를 두 번 부르면 컴파일 오류 E0382입니다.",
        python: "approved.pay()는 몇 번이든 불립니다. 두 번 지급을 막으려면 실행 중 검사를 직접 넣어야 합니다.",
    },
    Guide {
        title: "오류 처리",
        now: "모든 줄을 읽어 보고 깨진 줄을 종류별로 셉니다. 깨진 줄이 있어도 멈추지 않습니다.",
        rust: "parse_line은 Result<Claim, ParseError>를 돌려줍니다. match로 Ok와 Err를 모두 다뤄야 Claim을 꺼낼 수 있습니다.",
        python: "parse_line은 예외를 던집니다. try를 빠뜨려도 실행은 되고, 첫 깨진 줄에서 프로그램이 멈춥니다.",
    },
    Guide {
        title: "병렬 처리",
        now: "스레드 여러 개가 줄을 나눠 처리합니다. 오른쪽 막대가 스레드별 처리량입니다.",
        rust: "thread::scope 안의 스레드는 줄 목록을 빌려 읽고, 각자 집계표를 씁니다. 공유 값을 잠금 없이 고치면 컴파일 오류 E0499입니다.",
        python: "GIL 때문에 한 번에 한 스레드만 Python 코드를 실행합니다. 순수 계산은 스레드를 늘려도 거의 그대로입니다.",
    },
    Guide {
        title: "집계",
        now: "스레드별 집계표를 더해 최종 결과를 만듭니다. 합계 확인으로 사라진 청구가 없는지 봅니다.",
        rust: "스레드가 돌려준 집계표는 join한 쪽으로 소유권이 넘어옵니다. 공유하지 않고 넘겨받습니다.",
        python: "모양은 같지만 \"자기 칸에만 쓴다\"는 약속은 사람이 지켜야 합니다. 어겨도 실행은 됩니다.",
    },
];

/// 튜토리얼 시작 화면 문구.
pub const INTRO: Guide = Guide {
    title: "시작",
    now: "청구 처리기를 기능 하나씩 실행합니다. 단계는 5개: 데이터 읽기, 상태 전이, 오류 처리, 병렬 처리, 집계.",
    rust: "단계마다 그 기능에 쓰인 Rust 개념을 이 칸에 보여 줍니다.",
    python: "같은 단계에서 Python은 어떻게 다른지 이 칸에 보여 줍니다. Enter를 누르면 시작합니다.",
};

/// 튜토리얼 마지막 화면 문구.
pub const OUTRO: Guide = Guide {
    title: "끝",
    now: "다섯 단계를 모두 실행했습니다. q를 누르면 끝납니다.",
    rust: "다음: tutorial/ 폴더의 장별 문서와 demo/ 폴더의 장면 대본.",
    python: "같은 튜토리얼을 python3 -I python/app.py tutorial <csv>로 실행해 비교해 보세요.",
};
