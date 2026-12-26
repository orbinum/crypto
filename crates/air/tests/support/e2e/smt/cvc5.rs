//! `solve`: run cvc5 on an SMT-LIB script and return its answer: `sat`, `unsat` or
//! `unknown` (also when `limit_ms` runs out). `--no-dio-solve`: cvc5's Diophantine
//! solver stalls on the coefficients a limb weight (up to 2^104) and p put side by side;
//! branch and bound alone answers in milliseconds. The binary is `$CVC5`, or `cvc5` on the path. The scripts use linear
//! integer arithmetic only, which every cvc5 build reads.

use std::io::Write;
use std::process::{Command, Stdio};

pub fn solve(script: &str, limit_ms: Option<u64>) -> String {
    let bin = std::env::var("CVC5").unwrap_or_else(|_| "cvc5".into());
    let mut cmd = Command::new(&bin);
    cmd.args(["--lang=smt2", "--no-dio-solve"]);
    if let Some(ms) = limit_ms {
        cmd.arg(format!("--tlimit={ms}"));
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("cannot run {bin}: {e}; set CVC5 to cvc5's path"));
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!text.is_empty() || limit_ms.is_some(), "cvc5 failed: {err}");
    if text.is_empty() {
        "unknown".into()
    } else {
        text
    }
}
