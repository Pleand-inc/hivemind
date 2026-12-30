#![cfg(test)]

use std::thread;

use crate::hook_of_claude_code::assert_done;
use crate::quick_watcher::{said_in, seconds};
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{GONE, IDLE, ListedSession, R, WORKING, listed, sign_of, within};

const A_LOOK_IS_OVER: u64 = 13;

#[test]
fn the_setting() {
    for ends in [true, false] {
        let mut signs = ListedSession::new().gets_a_quick_companion();
        assert_eq!(signs.session.server.next_arrival(), sign_of(S, IDLE));

        signs.session.computer.tells_no_signs();
        thread::sleep(seconds(A_LOOK_IS_OVER));
        let starts = signs.session.agent.starts_of_the_list();
        signs.is_listed_with("busy");
        if ends {
            signs.open.session.is_killed();
            signs.open.wait_for_the_end_of_the_companion(within(17));
        }
        let meanwhile = signs.session.server.arrivals_within(seconds(60));

        assert_eq!(said_in(&meanwhile), [""; 0], "{ends}");
        assert_eq!(signs.session.agent.starts_of_the_list(), starts, "{ends}");
        if !ends {
            signs.session.computer.tells_signs();
            let arrivals = signs
                .session
                .server
                .arrivals_until(&sign_of(S, WORKING), within(12));
            assert_eq!(arrivals.len(), 1);
        }
    }
}

#[test]
fn a_sign_comes_after_the_signs_were_off_also_when_nothing_changed() {
    let mut signs = ListedSession::new().timed();
    assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);
    signs.session.computer.tells_no_signs();
    assert_eq!(signs.says_at(10), [""; 0]);

    signs.session.computer.tells_signs();

    assert_eq!(signs.says_at(20), [sign_of(S, IDLE)]);
}

#[test]
fn another_session_came_into_the_window_while_the_signs_were_off() {
    let mut signs = ListedSession::new().timed();
    assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);
    signs.session.computer.tells_no_signs();
    let entry = listed("idle", R, &signs.window.open.process);
    signs.session.agent.keeps_as_the_list(&[entry]);
    assert_eq!(signs.says_at(10), [""; 0]);

    signs.session.computer.tells_signs();

    assert_eq!(signs.says_at(20), [sign_of(S, GONE), sign_of(R, IDLE)]);
}

#[test]
fn the_hook_is_removed() {
    let mut signs = ListedSession::new().gets_a_quick_companion();
    assert_eq!(signs.session.server.next_arrival(), sign_of(S, IDLE));
    assert_done(&signs.session.computer.runs_the_hook_command("add"));

    assert_done(&signs.session.computer.runs_the_hook_command("remove"));
    signs.is_listed_with("busy");
    thread::sleep(seconds(5));
    signs.open.session.is_killed();

    signs.open.wait_for_the_end_of_the_companion(within(17));
    assert_eq!(signs.session.server.arrivals_since_the_last_look(), [""; 0]);
}
