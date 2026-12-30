#![cfg(test)]

use super::{R, Window, asked_for_the_works_of, beginning_with, input_of};
use crate::runs::start_with;
use crate::server::Reply;
use crate::session_on_the_record::S;

#[test]
fn other_ends() {
    for reason in [
        r#","reason":"prompt_input_exit""#,
        r#","reason":"resume""#,
        r#","reason":"logout""#,
        r#","reason":"other""#,
        "",
    ] {
        let window = Window::answered_with(vec![Reply::taken()]);
        let input = input_of(&format!(r#""hook_event_name":"SessionEnd"{reason}"#), S);

        assert_eq!(
            start_with(&input, &mut window.hook()).ended().status,
            Some(0)
        );

        assert_eq!(window.notes(), [""; 0], "{reason}");
    }
}

#[test]
fn other_starts() {
    for source in [
        r#","source":"startup""#,
        r#","source":"resume""#,
        r#","source":"compact""#,
        r#","source":"fork""#,
        r#","source":"elsewhere""#,
        "",
    ] {
        let window = Window::answered_with(Vec::new());
        window.is_cleared_of(S);

        beginning_with(source, R, &mut window.hook()).ended();

        assert_eq!(window.arrivals(), [asked_for_the_works_of(R)], "{source}");
        assert!(window.has_a_note_of(S), "{source}");
    }
}
