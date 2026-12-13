//! `code_only` keeps code and quotes and blanks what a literal holds: a URL in a string,
//! an escaped quote, a quote character; a lifetime is code. `SL` spells the two slashes
//! that open a line comment, so this file holds none outside a literal.

use orbinum_arch::source::code_only;

const SL: &str = "//";

#[test]
fn blanks_a_url_inside_a_string() {
    let code = code_only("let url = \"https://example.org\"; x");
    assert!(!code.contains(SL));
    assert!(code.starts_with("let url = \""));
    assert!(code.ends_with("\"; x"));
}

#[test]
fn keeps_a_comment_outside_a_string() {
    assert!(code_only(&format!("let a = \"b\"; {SL} c")).contains(&format!("{SL} c")));
}

#[test]
fn an_escaped_quote_does_not_close_the_string() {
    let code = code_only(&format!("f(\"a\\\"{SL}b\"); g()"));
    assert!(!code.contains(SL));
    assert!(code.ends_with("); g()"));
}

#[test]
fn a_quote_character_is_not_a_string() {
    let code = code_only(&format!("let q = '\"'; x {SL} y"));
    assert_eq!(code.matches(SL).count(), 1);
}

#[test]
fn a_lifetime_is_code() {
    assert_eq!(code_only("fn f<'a>(x: &'a str)"), "fn f<'a>(x: &'a str)");
}
