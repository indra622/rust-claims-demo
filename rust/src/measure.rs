//! bench 모드의 자체 측정: 경과 시간과 최대 메모리. (07장)
//!
//! 최대 메모리(RSS, 실제로 물리 메모리에 올라온 크기의 최댓값)는 운영체제 함수 getrusage로 읽는다.
//! 표준 라이브러리에 이 함수가 없어서 C 함수를 직접 선언한다. 외부 crate를 늘리지 않으려는 선택이다.

/// 프로세스가 지금까지 쓴 최대 RSS(바이트). 읽지 못하면 None.
#[cfg(unix)]
pub fn max_rss_bytes() -> Option<u64> {
    // struct rusage: timeval 두 개(각 16바이트) 다음에 long 14개. ru_maxrss가 그 첫 번째다.
    #[repr(C)]
    struct RUsage {
        times: [i64; 4],
        fields: [i64; 14],
    }
    extern "C" {
        fn getrusage(who: i32, usage: *mut RUsage) -> i32;
    }
    const RUSAGE_SELF: i32 = 0;
    let mut usage = RUsage { times: [0; 4], fields: [0; 14] };
    // unsafe: 컴파일러가 C 함수의 약속(포인터가 올바른 구조체를 가리킴)을 검사할 수 없어서 사람이 보증한다.
    let rc = unsafe { getrusage(RUSAGE_SELF, &mut usage) };
    if rc != 0 {
        return None;
    }
    let raw = usage.fields[0].max(0) as u64;
    // macOS는 바이트, Linux는 킬로바이트 단위로 돌려준다.
    if cfg!(target_os = "macos") {
        Some(raw)
    } else {
        Some(raw * 1024)
    }
}

#[cfg(not(unix))]
pub fn max_rss_bytes() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(unix)]
    fn rss_is_reasonable() {
        let rss = super::max_rss_bytes().expect("getrusage");
        assert!(rss > 100_000 && rss < 100_000_000_000, "{}", rss);
    }
}
