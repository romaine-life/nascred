//! The crate against the Go package's own answers, recorded by
//! compare_record_windows_test.go into compare/cases.jsonl (NASCRED_RECORD=1 go test -run
//! TestRecordForRust .), checked on every `cargo test`: the sign-in's every call, in
//! order, and its answer.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::*;

#[derive(serde::Deserialize)]
struct Case {
    op: String,
    #[serde(default)]
    desktop: bool,
    #[serde(default)]
    exists: bool,
    #[serde(default)]
    name: String,
    #[serde(default)]
    passwords: Vec<String>,
    #[serde(default)]
    writes: Vec<String>,
    #[serde(default)]
    reads: Vec<String>,
    #[serde(default)]
    deadline: i64,
    #[serde(default)]
    err: String,
    calls: Vec<String>,
    out: String,
}

type Calls = Rc<RefCell<Vec<String>>>;

/// Each answer in turn, the last again once they run out.
fn next(list: &[String], n: &Cell<usize>) -> String {
    let v = list[n.get().min(list.len() - 1)].clone();
    n.set(n.get() + 1);
    v
}

fn result(e: String) -> Result<(), Error> {
    if e.is_empty() { Ok(()) } else { Err(e.into()) }
}

fn replay(c: &Case) -> (Vec<String>, String) {
    let calls: Calls = Rc::default();
    let start = Instant::now() + Duration::from_secs(60);
    let elapsed = Rc::new(Cell::new(Duration::ZERO));
    let log = |calls: &Calls, s: String| calls.borrow_mut().push(s);
    let s = SignIn {
        desktop: c.desktop,
        name: c.name.clone(),
        exists: Box::new({
            let (calls, v) = (calls.clone(), c.exists);
            move || {
                log(&calls, "exists".into());
                v
            }
        }),
        read: Box::new({
            let (calls, list, n) = (calls.clone(), c.reads.clone(), Cell::new(0));
            move || {
                log(&calls, "read".into());
                result(next(&list, &n))
            }
        }),
        password: Box::new({
            let (calls, list, n) = (calls.clone(), c.passwords.clone(), Cell::new(0));
            move || {
                log(&calls, "password".into());
                let v = next(&list, &n);
                match v.strip_prefix("ok:") {
                    Some(pw) => Ok(pw.to_string()),
                    None => Err(v.into()),
                }
            }
        }),
        write: Box::new({
            let (calls, list, n) = (calls.clone(), c.writes.clone(), Cell::new(0));
            move |pw: &str| {
                log(&calls, format!("write:{pw}"));
                result(next(&list, &n))
            }
        }),
        now: Box::new({
            let (calls, elapsed) = (calls.clone(), elapsed.clone());
            move || {
                log(&calls, "now".into());
                start + elapsed.get()
            }
        }),
        sleep: Box::new({
            let (calls, elapsed) = (calls.clone(), elapsed.clone());
            move |d: Duration| {
                // Go's Duration.String for whole seconds.
                log(&calls, format!("sleep:{}s", d.as_secs()));
                elapsed.set(elapsed.get() + d);
            }
        }),
    };
    let deadline = if c.deadline < 0 {
        start - Duration::from_secs(c.deadline.unsigned_abs())
    } else {
        start + Duration::from_secs(c.deadline as u64)
    };
    let out = match c.op.as_str() {
        "run" => match s.run(deadline) {
            Ok(()) => "ok".to_string(),
            Err(e) => format!("error: {e}"),
        },
        "signed_in" => s.signed_in().to_string(),
        "final" => is_final(&c.err).to_string(),
        op => panic!("unknown op {op}"),
    };
    drop(s);
    let calls = calls.borrow().clone();
    (calls, out)
}

#[test]
fn compare_with_go() {
    let file = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../compare/cases.jsonl"
    ))
    .unwrap();
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    let mut fails = Vec::new();
    let mut calls_total = 0;
    for line in file.lines() {
        let c: Case = serde_json::from_str(line).unwrap();
        let (calls, out) = replay(&c);
        calls_total += c.calls.len();
        *counts.entry(c.op.clone()).or_default() += 1;
        if calls != c.calls || out != c.out {
            fails.push(format!("{line}\n  Rust calls {calls:?}, answer {out:?}"));
        }
    }
    eprintln!(
        "compared with Go: {counts:?}, {calls_total} calls, {} differ",
        fails.len()
    );
    assert!(
        fails.is_empty(),
        "{} differ:\n{}",
        fails.len(),
        fails[..fails.len().min(10)].join("\n")
    );
}
