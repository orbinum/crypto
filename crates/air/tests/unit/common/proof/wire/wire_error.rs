//! `WireError`: each variant has its own message, and a value refusing its data through
//! serde's `custom` is `Invalid`, encoding or decoding.

use orbinum_air::common::proof::wire::WireError;

#[test]
fn each_error_says_what_it_is() {
    let all = [
        WireError::Unsupported,
        WireError::Truncated,
        WireError::NonCanonical,
        WireError::TooLong,
        WireError::Trailing,
        WireError::Invalid,
    ];
    let messages: Vec<String> = all.iter().map(|e| e.to_string()).collect();
    for (i, m) in messages.iter().enumerate() {
        assert!(!m.is_empty());
        assert!(!messages[i + 1..].contains(m));
    }
}

#[test]
fn custom_errors_are_invalid() {
    assert_eq!(
        <WireError as serde::ser::Error>::custom("x"),
        WireError::Invalid
    );
    assert_eq!(
        <WireError as serde::de::Error>::custom("x"),
        WireError::Invalid
    );
}
