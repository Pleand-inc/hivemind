#![cfg(test)]

use std::ops::Range;
use std::thread;
use std::time::Duration;

use crate::agent::TestAgent;
use crate::companions::hook_of;
use crate::following_a_cleared_session::{
    HOLDS_MOVE_THE_BUTTON, R, Window, asked_for_the_works_of, beginning_after_a_clear, followed,
};
use crate::hook_of_claude_code::{a_hivemind_whose_companion_is_slow, assert_done};
use crate::runs::Ran;
use crate::server::{Reply, Then, answer};
use crate::session_on_the_record::S;
use crate::terminal::{HOLDER, NEVER_ENDS, TestTerminal};

const FIVE_SECONDS: Range<Duration> = Duration::from_millis(4_900)..Duration::from_secs(7);
const THE_THREE_WAITS: Range<Duration> = Duration::from_secs(7)..Duration::from_secs(9);

fn after(seconds: u64, status: u16, body: &str) -> Reply {
    Reply {
        at_once: Vec::new(),
        then: Then::After(Duration::from_secs(seconds), answer(status, body)),
    }
}

fn window_answered_with(following: Reply, list: Reply) -> Window {
    let window = Window::answered_with(vec![following]);
    window.server.answers_each_list_with(list);
    window.is_cleared_of(S);
    window
}

fn assert_ended_within(limits: &Range<Duration>, hook: &Ran) {
    assert_done(hook);
    assert!(limits.contains(&hook.lasted), "{:?}", hook.lasted);
}

#[test]
fn a_following_that_does_not_come_back() {
    let window = window_answered_with(Reply::silence(), Reply::silence());

    let hook = window.begins_after_a_clear(R);

    assert_ended_within(&FIVE_SECONDS, &hook);
    assert_eq!(
        window.server.arrivals_since_the_last_look(),
        [followed(R, &[S])]
    );
}

#[test]
fn a_following_that_is_refused_late() {
    let window = window_answered_with(after(3, 500, ""), Reply::silence());

    let hook = window.begins_after_a_clear(R);

    assert_ended_within(&FIVE_SECONDS, &hook);
    assert_eq!(
        window.server.arrivals_since_the_last_look(),
        [followed(R, &[S]), asked_for_the_works_of(R)]
    );
}

fn assert_that_three_long_waits_end_in_time(following: Reply, list: Reply) {
    let window = window_answered_with(following, list);
    let agent = TestAgent::that_starts_a_session();
    let hivemind = a_hivemind_whose_companion_is_slow(&agent);
    let terminal = TestTerminal::whose_program_does(NEVER_ENDS);
    let mut hook = hook_of(&hivemind, &window.computer, &window.open.process);

    let hook = beginning_after_a_clear(R, hook.env(HOLDER, terminal.program())).ended();

    assert_ended_within(&THE_THREE_WAITS, &hook);
    assert!(hook.output.contains("move-the-button"), "{}", hook.output);
}

#[test]
fn each_wait_after_a_clear_is_long() {
    thread::scope(|scope| {
        scope.spawn(|| {
            assert_that_three_long_waits_end_in_time(
                after(3, 500, ""),
                after(1, 200, HOLDS_MOVE_THE_BUTTON),
            );
        });
        scope.spawn(|| {
            assert_that_three_long_waits_end_in_time(
                after(4, 200, HOLDS_MOVE_THE_BUTTON),
                Reply::silence(),
            );
        });
    });
}
