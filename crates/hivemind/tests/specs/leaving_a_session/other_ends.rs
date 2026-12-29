#![cfg(test)]

use super::{LeftSession, assert_ends_without_a_word, input_of_an_end_with};
use crate::runs::start_with;

#[test]
fn other_reasons() {
    for beside in [
        r#","reason":"clear""#,
        r#","reason":"resume""#,
        r#","reason":"logout""#,
        r#","reason":"other""#,
        r#","reason":"prompt_input_exit_of_a_later_version""#,
        r#","reason":7"#,
        "",
    ] {
        let left = LeftSession::answered_with(Vec::new());

        let hook = start_with(&input_of_an_end_with(beside), &mut left.hook()).ended();

        assert_ends_without_a_word(&hook);
        assert_eq!(left.said(), [""; 0], "{beside}");
    }
}
