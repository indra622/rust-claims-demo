//! bacon이 내보낸 .bacon-locations를 읽어 "컴파일러 상태"를 만든다. (후속 01)
//!
//! bacon(rust/ 폴더를 감시하며 저장할 때마다 cargo check를 돌리는 도구)은 bacon.toml 설정에 따라
//! 검사가 끝날 때마다 이 파일을 다시 쓴다. 에러가 없으면 빈 파일이다.
//! 한 줄 형식(탭 구분): 항목 번호, 종류, 경로, 줄, 칸, 메시지, 문맥

use std::path::Path;
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diag {
    pub kind: String,         // "error" 또는 "warning"
    pub code: Option<String>, // "E0382" 같은 에러 코드 (문맥에서 찾은 경우)
    pub path: String,         // "src/process.rs"
    pub line: u32,
    pub column: u32,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompilerStatus {
    /// 파일이 없음: bacon이 돌고 있지 않거나 내보내기가 꺼져 있다.
    Missing,
    /// 마지막 검사 뒤 지난 시간과, 항목(진단)마다 첫 위치 하나씩.
    Checked { age: Duration, diags: Vec<Diag> },
}

/// bacon이 지금 떠 있는지. bacon.toml의 listen = true로 bacon이 만든 소켓에 접속해 본다.
/// (bacon을 끄면 소켓 파일은 남지만 접속은 거절된다.)
pub fn is_running(locations_file: &Path) -> bool {
    let socket = locations_file.with_file_name(".bacon.socket");
    std::os::unix::net::UnixStream::connect(socket).is_ok()
}

pub fn read_status(path: &Path) -> CompilerStatus {
    let Ok(text) = std::fs::read_to_string(path) else {
        return CompilerStatus::Missing;
    };
    let age = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .unwrap_or_default();
    CompilerStatus::Checked { age, diags: parse(&text) }
}

/// 파일 내용을 진단 목록으로 바꾼다. 같은 항목 번호의 줄은 첫 줄(주 위치)만 쓴다.
pub fn parse(text: &str) -> Vec<Diag> {
    let mut diags: Vec<Diag> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut single_code: Option<String> = None;
    for line in text.lines() {
        let parts: Vec<&str> = line.splitn(7, '\t').collect();
        if parts.len() < 6 {
            continue;
        }
        let idx = parts[0].to_string();
        if seen.contains(&idx) {
            continue;
        }
        seen.push(idx);
        let context = parts.get(6).copied().unwrap_or("");
        if context.contains("For more information about this error, try") {
            single_code = single_code.or_else(|| find_code(context));
        }
        diags.push(Diag {
            kind: parts[1].to_string(),
            code: find_code(context),
            path: short_path(parts[2]),
            line: parts[3].parse().unwrap_or(0),
            column: parts[4].parse().unwrap_or(0),
            message: parts[5].to_string(),
        });
    }
    // 문맥 끝의 "rustc --explain E0004"는 마지막 항목에만 붙을 수 있다.
    // 메시지가 같은 다른 항목에서 코드를 빌려 채운다.
    for i in 0..diags.len() {
        if diags[i].code.is_none() {
            let same = diags.iter().find(|d| d.message == diags[i].message && d.code.is_some());
            diags[i].code = same.and_then(|d| d.code.clone());
        }
    }
    // rustc는 에러 코드가 한 종류일 때만 "about this error"(단수)라고 쓴다.
    // 그때는 메시지가 조금 달라도(`Verdict::Hold(_)`와 `&Verdict::Hold(_)`) 모든 항목이 그 코드다.
    if let Some(code) = single_code {
        for d in diags.iter_mut().filter(|d| d.code.is_none()) {
            d.code = Some(code.clone());
        }
    }
    diags
}

/// "...rustc --explain E0382..."에서 "E0382"를 찾는다.
fn find_code(context: &str) -> Option<String> {
    let start = context.find("--explain E")? + "--explain ".len();
    let code: String = context[start..].chars().take(5).collect();
    let ok = code.len() == 5 && code[1..].chars().all(|c| c.is_ascii_digit());
    ok.then_some(code)
}

/// 절대 경로를 "src/..."로 줄인다.
fn short_path(path: &str) -> String {
    match path.rfind("/src/") {
        Some(i) => path[i + 1..].to_string(),
        None => path.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bacon_export() {
        // bacon 3.26.0이 실제로 쓴 줄 모양(장면 2)을 줄였다.
        let text = "0\terror\t/x/rust/src/process.rs\t68\t11\tnon-exhaustive patterns: `Verdict::Hold(_)` not covered\t ctx\n\
                    0\terror\t/x/rust/src/model.rs\t105\t10\tnon-exhaustive patterns: `Verdict::Hold(_)` not covered\t ctx\n\
                    1\terror\t/x/rust/src/tui.rs\t222\t41\tnon-exhaustive patterns: `Verdict::Hold(_)` not covered\t try `rustc --explain E0004`.\n";
        let d = parse(text);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].path, "src/process.rs");
        assert_eq!(d[0].line, 68);
        assert_eq!(d[0].code.as_deref(), Some("E0004")); // 같은 메시지의 다른 항목에서 빌림
        assert_eq!(d[1].code.as_deref(), Some("E0004"));
        assert!(parse("").is_empty());
    }

    #[test]
    fn single_code_fills_items_with_other_message() {
        // 후속 03 장면 2: 두 번째 match는 참조를 받아 메시지 앞에 &가 붙는다. bacon 3.26.0 실제 줄을 줄였다.
        let text = "1\terror\t/x/rust/src/process.rs\t73\t11\tnon-exhaustive patterns: `Verdict::Hold(_)` not covered\t ctx\n\
                    2\terror\t/x/rust/src/tutorial.rs\t233\t11\tnon-exhaustive patterns: `&Verdict::Hold(_)` not covered\t For more information about this error, try `rustc --explain E0004`.\n";
        let d = parse(text);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].code.as_deref(), Some("E0004"));
        assert_eq!(d[1].code.as_deref(), Some("E0004"));
        // 코드가 여러 종류면("Some errors have detailed explanations") 빌려 오지 않는다.
        let mixed = text.replace("For more information about this error, try `rustc --explain E0004`.", "Some errors have detailed explanations: E0004, E0308. For more information about an error, try `rustc --explain E0004`.");
        assert_eq!(parse(&mixed)[0].code, None);
    }
}
