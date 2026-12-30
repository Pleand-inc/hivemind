#![cfg(test)]

use std::time::Instant;

use crate::companions::{Accompanied, OpenSession};
use crate::quick_watcher::{said_in, seconds};
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{
    ASKING, GONE, IDLE, ListedSession, R, SessionWithSigns, WORKING, Window, listed, sign_of,
    within,
};

#[test]
fn another_session_in_the_window() {
    let signs = ListedSession::new().gets_a_quick_companion();
    let server = &signs.session.server;
    assert_eq!(server.next_arrival(), sign_of(S, IDLE));

    signs
        .session
        .agent
        .keeps_as_the_list(&[listed("idle", R, signs.process())]);
    let changed = Instant::now();

    let arrivals = server.arrivals_within(seconds(40));
    assert_eq!(said_in(&arrivals), [sign_of(S, GONE), sign_of(R, IDLE)]);
    let gone = arrivals[1].at - changed;
    assert!(gone < within(17), "{gone:?}");
}

#[test]
fn the_earlier_session_goes_on_in_another_window() {
    let mut signs = ListedSession::new().timed();
    assert_eq!(signs.says_at(0), [sign_of(S, IDLE)]);
    let another = OpenSession::new();
    signs.session.agent.keeps_as_the_list(&[
        listed("idle", R, &signs.window.open.process),
        listed("idle", S, &another.process),
    ]);

    assert_eq!(signs.says_from_to(10, 40), [(10, sign_of(R, IDLE))]);
}

#[test]
fn one_of_two_windows_works() {
    for (first, second, body) in [
        ("idle", "busy", WORKING),
        ("idle", "waiting", ASKING),
        ("idle", "resting", IDLE),
        ("waiting", "busy", WORKING),
    ] {
        let mut signs = ListedSession::new().timed();
        let mut other = Window::on(&signs.session.computer, OpenSession::new());
        signs.session.agent.keeps_as_the_list(&[
            listed(first, S, &signs.window.open.process),
            listed(second, S, &other.open.process),
        ]);

        let of_the_first = signs.says_at(0);
        other.is_looked_at(10);
        let of_the_second = signs.session.server.arrivals_since_the_last_look();

        assert_eq!(of_the_first, [sign_of(S, body)], "{first} {second}");
        assert_eq!(of_the_second, of_the_first, "{first} {second}");
    }
}

#[test]
fn one_of_two_windows_is_closed() {
    let SessionWithSigns {
        session,
        open: mut first,
    } = ListedSession::new().gets_a_quick_companion();
    assert_eq!(session.server.next_arrival(), sign_of(S, IDLE));
    let mut second = Accompanied::quickly_on(&session.computer);
    session.agent.keeps_as_the_list(
        &[&first, &second].map(|window| listed("idle", S, &window.session.process)),
    );
    assert_eq!(session.server.next_arrival(), sign_of(S, IDLE));

    first.session.is_killed();
    session.lists_s_with("idle", &second.session.process);
    first.wait_for_the_end_of_the_companion(within(17));

    let meanwhile = session.server.arrivals_within(seconds(25));
    assert_eq!(said_in(&meanwhile), [""; 0]);
    second.session.is_killed();
    second.wait_for_the_end_of_the_companion(within(17));
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [sign_of(S, GONE)]
    );
}
