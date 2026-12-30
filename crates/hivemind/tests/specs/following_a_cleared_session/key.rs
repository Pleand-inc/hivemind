#![cfg(test)]

use super::{R, Window};
use crate::server::Reply;
use crate::session_on_the_record::{S, address_at_which_nothing_listens, assert_holds_each};
use crate::work::KEY;

#[test]
fn a_refusal_and_no_server() {
    for (is_reached, happened) in [(true, "401"), (false, "no answer")] {
        let refusal = Reply::of(401, &format!(r#"{{"key":"{KEY}"}}"#));
        let window = Window::answered_with(vec![refusal.clone()]);
        window.server.answers_each_list_with(refusal);
        if !is_reached {
            window.computer.replace_in_the_settings(
                &window.server.address(),
                &address_at_which_nothing_listens(),
            );
        }
        window.is_cleared_of(S);

        let hook = window.begins_after_a_clear(R);

        assert_holds_each(&hook.output, &["f06b9564", happened]);
        assert!(!hook.output.contains(KEY), "{}", hook.output);
        assert!(!hook.errors().contains(KEY), "{}", hook.errors());
    }
}
