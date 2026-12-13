//! `Violation` displays as `file:line [rule] message`.

use orbinum_arch::rules::Violation;

#[test]
fn displays_file_line_rule_and_message() {
    let violation = Violation::new("src/a.rs", 3, "header", "missing");
    assert_eq!(violation.to_string(), "src/a.rs:3 [header] missing");
}
