#![cfg(test)]

use std::fs::File;

use crate::computer::Computer;
use crate::processes::LONGEST_WAIT;
use crate::quick_watcher::said_beside_heartbeats_in;
use crate::server::{ASKED_FOR_A_WORK, Reply};
use crate::session::Session;
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{IDLE, ListedSession, WORKING, sign_of, within};
use crate::work::{ANSWER_WITHOUT_A_WORK, W};

const TAKES_NONE: &str = r#""take":false"#;
const TAKES: &str = r#""take":true"#;

fn has_one_session_at_work(session: &Session) -> File {
    let computer = &session.computer;
    computer.replace_in_the_settings(TAKES_NONE, TAKES);
    computer.holds_a_session_of(W, session.agent.leaves_a_session());
    computer.holds_the_lock_of_the_watcher_of(W)
}

fn assert_that_a_change_is_told(listed: ListedSession, asked_for_works: &[&str]) {
    let signs = listed.gets_a_quick_companion();
    let server = &signs.session.server;
    let first = server.arrivals_until(&sign_of(S, IDLE), LONGEST_WAIT);
    let said: Vec<_> = asked_for_works
        .iter()
        .copied()
        .chain([sign_of(S, IDLE).as_str()])
        .map(str::to_owned)
        .collect();
    assert_eq!(said_beside_heartbeats_in(&first), said);

    signs.is_listed_with("busy");

    server.arrivals_until(&sign_of(S, WORKING), within(17));
}

fn changed_in_the_settings(change: impl FnOnce(&Computer)) -> ListedSession {
    let listed = ListedSession::new();
    change(&listed.session.computer);
    listed
}

#[test]
fn a_computer_that_takes_no_work() {
    assert_that_a_change_is_told(ListedSession::new(), &[]);

    assert_that_a_change_is_told(
        changed_in_the_settings(|computer| {
            computer.replace_in_the_settings(TAKES_NONE, r#""take":false,"remind":false"#);
        }),
        &[],
    );

    let whose_server_named_a_pause = ListedSession::answered_with(vec![Reply::with_retry_after(
        "600",
        200,
        ANSWER_WITHOUT_A_WORK,
    )]);
    whose_server_named_a_pause
        .session
        .computer
        .replace_in_the_settings(TAKES_NONE, TAKES);
    assert_that_a_change_is_told(whose_server_named_a_pause, &[ASKED_FOR_A_WORK]);

    let with_enough_at_work = ListedSession::new();
    let _watched = has_one_session_at_work(&with_enough_at_work.session);
    assert_that_a_change_is_told(with_enough_at_work, &[]);
}
