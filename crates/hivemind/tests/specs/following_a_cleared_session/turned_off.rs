#![cfg(test)]

use super::{R, Window, beginning_after_a_clear, followed, passed_on};
use crate::hook_of_claude_code::assert_done;
use crate::server::Reply;
use crate::session_on_the_record::S;
use crate::terminal::{HOLDER, TestTerminal};

#[test]
fn both_are_off() {
    for (answer, note_stays) in [
        (passed_on(), false),
        (Reply::of(409, ""), false),
        (Reply::of(404, ""), true),
        (Reply::of(500, ""), true),
        (Reply::silence(), true),
    ] {
        let window = Window::answered_with(vec![answer]);
        window
            .computer
            .replace_in_the_settings(r#""take""#, r#""remind":false,"take""#);
        window.is_cleared_of(S);

        let terminal = TestTerminal::new();
        let mut hook = window.hook();
        let hook = beginning_after_a_clear(R, hook.env(HOLDER, terminal.program())).ended();

        assert_done(&hook);
        assert_eq!(hook.output, "");
        assert_eq!(terminal.starts(), [""; 0]);
        assert_eq!(window.arrivals(), [followed(R, &[S])]);
        assert_eq!(window.has_a_note_of(S), note_stays);
    }
}
