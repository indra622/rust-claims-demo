//! 앱 안에서 속도를 재는 일. hyperfine이 있으면 hyperfine을 실제로 실행한다. (후속 01)
//!
//! hyperfine은 같은 명령을 여러 번 돌려 평균과 표준편차(흔들림 폭)를 내는 측정 도구다.
//! 여기서는 두 구현 x 스레드 1/4/8 = 명령 6개를 하나씩 hyperfine에 넘기고(`--export-json`),
//! 결과 JSON에서 평균, 표준편차, 최소, 최대를 읽는다.
//! hyperfine이 없으면 각 bench를 직접 1번 버리고 RUNS번 돌려 TIMING 줄의 시간으로 대신한다.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

pub const WARMUP: usize = 1;
pub const RUNS: usize = 5;
pub const THREADS: [usize; 3] = [1, 4, 8];

#[derive(Debug, Clone, PartialEq)]
pub enum Method {
    Hyperfine(String), // 버전 문자열
    SelfBench,         // hyperfine이 없어서 자체 bench로 대신함
}

#[derive(Debug, Clone)]
pub struct Row {
    pub lang: &'static str, // "Rust" 또는 "Python"
    pub threads: usize,
    pub mean: f64, // 초
    pub stddev: f64,
    pub min: f64,
    pub max: f64,
}

/// 화면 스레드와 측정 스레드가 함께 보는 상태. Mutex로 감싸서 쓴다.
#[derive(Debug, Clone)]
pub struct MeasureState {
    pub method: Option<Method>,
    pub done_steps: usize,
    pub total_steps: usize,
    pub current: String,
    pub rows: Vec<Row>,
    pub error: Option<String>,
    pub finished: bool,
    pub out_dir: PathBuf,
    pub started: Instant,
    pub finished_after: Option<f64>,
}

impl MeasureState {
    pub fn elapsed(&self) -> f64 {
        self.finished_after.unwrap_or_else(|| self.started.elapsed().as_secs_f64())
    }
}

/// 측정할 명령 하나.
struct Target {
    lang: &'static str,
    threads: usize,
    program: String,
    args: Vec<String>,
}

impl Target {
    fn shell_line(&self) -> String {
        let mut parts = vec![sh_quote(&self.program)];
        parts.extend(self.args.iter().map(|a| sh_quote(a)));
        parts.join(" ")
    }
    fn file_stem(&self) -> String {
        format!("{}-t{}", self.lang.to_lowercase(), self.threads)
    }
}

fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn targets(rust_exe: &Path, python_app: &Path, csv: &str) -> Vec<Target> {
    let mut list = Vec::new();
    for n in THREADS {
        list.push(Target {
            lang: "Rust",
            threads: n,
            program: rust_exe.display().to_string(),
            args: vec!["bench".into(), csv.into(), "--threads".into(), n.to_string()],
        });
    }
    for n in THREADS {
        list.push(Target {
            lang: "Python",
            threads: n,
            program: String::from("python3"),
            args: vec![
                "-I".into(),
                python_app.display().to_string(),
                "bench".into(),
                csv.into(),
                "--threads".into(),
                n.to_string(),
            ],
        });
    }
    list
}

/// hyperfine 실행 파일 이름. 환경 변수 HYPERFINE으로 바꿀 수 있다(없는 경로를 주면 대체 경로 시험).
fn hyperfine_program() -> String {
    std::env::var("HYPERFINE").unwrap_or_else(|_| String::from("hyperfine"))
}

fn hyperfine_version(program: &str) -> Option<String> {
    let out = Command::new(program).arg("--version").output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// 새 스레드에서 측정을 시작한다. 돌려준 Arc로 진행 상황을 볼 수 있다.
pub fn spawn(rust_exe: PathBuf, python_app: PathBuf, csv: String, out_dir: PathBuf) -> Arc<Mutex<MeasureState>> {
    let list = targets(&rust_exe, &python_app, &csv);
    let state = Arc::new(Mutex::new(MeasureState {
        method: None,
        done_steps: 0,
        total_steps: list.len(),
        current: String::from("준비 중"),
        rows: Vec::new(),
        error: None,
        finished: false,
        out_dir: out_dir.clone(),
        started: Instant::now(),
        finished_after: None,
    }));
    let shared = Arc::clone(&state);
    thread::spawn(move || {
        let outcome = run_all(&list, &out_dir, &shared);
        let mut s = shared.lock().expect("잠금이 오염됨");
        if let Err(e) = outcome {
            s.error = Some(e);
        }
        s.finished = true;
        s.finished_after = Some(s.started.elapsed().as_secs_f64());
        s.current = String::from("끝");
    });
    state
}

fn run_all(list: &[Target], out_dir: &Path, state: &Mutex<MeasureState>) -> Result<(), String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {}", out_dir.display(), e))?;
    let program = hyperfine_program();
    let method = match hyperfine_version(&program) {
        Some(v) => Method::Hyperfine(v),
        None => Method::SelfBench,
    };
    state.lock().expect("잠금이 오염됨").method = Some(method.clone());

    let mut summary = String::new();
    for (i, t) in list.iter().enumerate() {
        state.lock().expect("잠금이 오염됨").current = format!("{} 스레드 {}", t.lang, t.threads);
        let row = match &method {
            Method::Hyperfine(_) => run_hyperfine(&program, t, out_dir)?,
            Method::SelfBench => run_self_bench(t)?,
        };
        summary.push_str(&format!(
            "{} threads={} mean={:.4} stddev={:.4} min={:.4} max={:.4}\n",
            t.lang, t.threads, row.mean, row.stddev, row.min, row.max
        ));
        let mut s = state.lock().expect("잠금이 오염됨");
        s.rows.push(row);
        s.done_steps = i + 1;
    }
    let header = match &method {
        Method::Hyperfine(v) => format!("# {} --warmup {} --runs {}\n", v, WARMUP, RUNS),
        Method::SelfBench => format!("# 자체 bench: 1번 버리고 {}번, TIMING total_s\n", RUNS),
    };
    std::fs::write(out_dir.join("summary.txt"), header + &summary).map_err(|e| e.to_string())?;
    Ok(())
}

fn run_hyperfine(program: &str, t: &Target, out_dir: &Path) -> Result<Row, String> {
    let json = out_dir.join(format!("hyperfine-{}.json", t.file_stem()));
    let out = Command::new(program)
        .args(["--warmup", &WARMUP.to_string(), "--runs", &RUNS.to_string(), "--style", "basic"])
        .arg("--export-json")
        .arg(&json)
        .args(["--command-name", &format!("{} threads={}", t.lang, t.threads)])
        .arg(t.shell_line())
        .output()
        .map_err(|e| format!("hyperfine 실행 실패: {}", e))?;
    let log = out_dir.join(format!("hyperfine-{}.log", t.file_stem()));
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    let _ = std::fs::write(&log, &text);
    if !out.status.success() {
        return Err(format!("hyperfine이 실패함 ({}): {}", t.shell_line(), text.lines().last().unwrap_or("")));
    }
    let text = std::fs::read_to_string(&json).map_err(|e| format!("{}: {}", json.display(), e))?;
    let body = wall_clock_section(&text);
    Ok(Row {
        lang: t.lang,
        threads: t.threads,
        mean: json_number(body, "mean").ok_or("JSON에 mean이 없음")?,
        stddev: json_number(body, "stddev").unwrap_or(0.0),
        min: json_number(body, "min").ok_or("JSON에 min이 없음")?,
        max: json_number(body, "max").ok_or("JSON에 max가 없음")?,
    })
}

/// hyperfine이 없을 때: bench를 직접 돌리고 TIMING 줄의 total_s(파일 읽기 + 처리)를 모은다.
fn run_self_bench(t: &Target) -> Result<Row, String> {
    let mut times = Vec::new();
    for i in 0..(1 + RUNS) {
        let out = Command::new(&t.program)
            .args(&t.args)
            .output()
            .map_err(|e| format!("{} 실행 실패: {}", t.program, e))?;
        let text = String::from_utf8_lossy(&out.stdout);
        let total = text
            .lines()
            .find(|l| l.starts_with("TIMING "))
            .and_then(|l| l.split_whitespace().find_map(|kv| kv.strip_prefix("total_s=")))
            .and_then(|v| v.parse::<f64>().ok())
            .ok_or(format!("TIMING 줄을 찾지 못함: {}", t.shell_line()))?;
        if i > 0 {
            times.push(total); // 첫 번째(i == 0)는 warmup으로 버린다
        }
    }
    let n = times.len() as f64;
    let mean = times.iter().sum::<f64>() / n;
    let var = times.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    Ok(Row {
        lang: t.lang,
        threads: t.threads,
        mean,
        stddev: var.sqrt(),
        min: times.iter().cloned().fold(f64::INFINITY, f64::min),
        max: times.iter().cloned().fold(0.0, f64::max),
    })
}

/// hyperfine 2.x JSON은 summary 아래에 지표별 통계가 있다(cpu_cycles, time_wall_clock 등).
/// 그중 벽시계 시간(time_wall_clock) 묶음만 잘라 낸다. 1.x JSON(최상위에 mean)이면 전체를 돌려준다.
pub fn wall_clock_section(text: &str) -> &str {
    let Some(summary) = text.find("\"summary\"") else {
        return text;
    };
    let rest = &text[summary..];
    let Some(start) = rest.find("\"time_wall_clock\"") else {
        return text;
    };
    let section = &rest[start..];
    let end = section.find('}').unwrap_or(section.len());
    &section[..end]
}

/// JSON 문자열에서 `"key": 숫자`의 숫자를 읽는다. 결과 하나짜리 hyperfine JSON만 다룬다.
/// (serde를 넣지 않으려고 아주 좁은 용도로만 쓴다.)
pub fn json_number(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\":", key);
    let start = text.find(&pat)? + pat.len();
    let rest = text[start..].trim_start();
    let end = rest.find([',', '\n', '}']).unwrap_or(rest.len());
    rest[..end].trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_hyperfine_json_numbers() {
        let body = r#"{"results": [{"command": "Rust threads=1", "mean": 0.1834, "stddev": 0.0042,
            "median": 0.18, "user": 0.1, "system": 0.05, "min": 0.1790, "max": 0.1890, "times": [0.18]}]}"#;
        assert_eq!(json_number(body, "mean"), Some(0.1834));
        assert_eq!(json_number(body, "stddev"), Some(0.0042));
        assert_eq!(json_number(body, "min"), Some(0.179));
        assert_eq!(json_number(body, "max"), Some(0.189));
        assert_eq!(json_number(r#"{"stddev": null}"#, "stddev"), None);
    }

    #[test]
    fn reads_hyperfine_2_wall_clock() {
        // hyperfine 2.0.0이 실제로 쓴 모양을 줄였다. cpu_cycles의 mean을 읽으면 안 된다.
        let body = r#"{"results":[{"name":"Rust threads=1","measurements":[{"time_wall_clock":{"value":0.18,"unit":"second"}}],
            "summary":{"cpu_cycles":{"count":5,"mean":736443234.8,"stddev":24477567.6,"min":699595391.0,"max":767818199.0},
            "time_cpu":{"unit":"second","count":5,"mean":0.1841,"stddev":0.0053,"min":0.17,"max":0.19},
            "time_wall_clock":{"unit":"second","count":5,"mean":0.1863,"stddev":0.0048,"median":0.1864,"min":0.1800,"max":0.1935}}}]}"#;
        let wall = wall_clock_section(body);
        assert_eq!(json_number(wall, "mean"), Some(0.1863));
        assert_eq!(json_number(wall, "stddev"), Some(0.0048));
        assert_eq!(json_number(wall, "min"), Some(0.18));
        assert_eq!(json_number(wall, "max"), Some(0.1935));
    }

    #[test]
    fn quotes_for_shell() {
        assert_eq!(sh_quote("a b"), "'a b'");
        assert_eq!(sh_quote("it's"), "'it'\\''s'");
    }
}
