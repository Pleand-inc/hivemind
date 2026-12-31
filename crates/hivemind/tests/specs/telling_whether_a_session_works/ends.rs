#![cfg(test)]

use std::thread;
use std::time::Duration;

use crate::bridges::keeps_a_note_of_the_end_of_s;
use crate::companions::{Accompanied, OpenSession};
use crate::leaving_a_session::told_the_leaving_of;
use crate::quick_watcher::{said_in, seconds};
use crate::server::Reply;
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{
    GONE, IDLE, ListedSession, R, SessionWithSigns, WORKING, listed, sign_of, within,
};

const LONGEST_WAIT_FOR_AN_ANSWER: Duration = Duration::from_secs(10);

fn assert_that_the_companion_ends_and_says(
    said: &[String],
    longest: Duration,
    signs: &mut SessionWithSigns,
) {
    signs.open.wait_for_the_end_of_the_companion(longest);
    assert_eq!(
        signs.session.server.arrivals_since_the_last_look(),
        said,
        "{longest:?}"
    );
}

#[test]
fn the_process_ends_in_the_middle_of_a_turn() {
    for end in [OpenSession::is_killed, OpenSession::ends] {
        let listed = ListedSession::new();
        listed.is_listed_with("busy");
        let mut signs = listed.gets_a_quick_companion();
        assert_eq!(signs.session.server.next_arrival(), sign_of(S, WORKING));

        end(&mut signs.open.session);
        signs.session.agent.keeps_as_the_list(&[]);

        assert_that_the_companion_ends_and_says(&[sign_of(S, GONE)], within(17), &mut signs);
    }
}

#[test]
fn the_session_goes_on_in_another_process() {
    for goes_on in [true, false] {
        let mut signs = ListedSession::new().gets_a_quick_companion();
        assert_eq!(signs.session.server.next_arrival(), sign_of(S, IDLE));
        let another = OpenSession::new();

        if goes_on {
            signs.session.lists_s_with("idle", &another.process);
        }
        signs.open.session.is_killed();

        let gone = [sign_of(S, GONE)];
        let said = if goes_on { &[][..] } else { &gone };
        assert_that_the_companion_ends_and_says(said, within(17), &mut signs);
    }
}

#[test]
fn both_windows_of_a_session_are_killed_at_once() {
    let SessionWithSigns {
        session,
        open: mut first,
    } = ListedSession::new().gets_a_quick_companion();
    assert_eq!(session.server.next_arrival(), sign_of(S, IDLE));
    let mut second = Accompanied::quickly_on(&session.computer);
    session.agent.keeps_as_the_list(
        &[&first, &second].map(|window| listed("busy", S, &window.session.process)),
    );
    for _ in [&first, &second] {
        assert_eq!(session.server.next_arrival(), sign_of(S, WORKING));
    }

    first.session.is_killed();
    second.session.is_killed();

    for window in [&mut first, &mut second] {
        window.wait_for_the_end_of_the_companion(within(17));
    }
    let said = session.server.arrivals_since_the_last_look();
    assert_eq!(said, [sign_of(S, GONE), sign_of(S, GONE)]);
}

#[test]
fn a_session_that_gave_no_sign() {
    let listed_session = ListedSession::new();
    let another = OpenSession::new();
    listed_session
        .session
        .agent
        .keeps_as_the_list(&[listed("idle", R, &another.process)]);
    let mut signs = listed_session.gets_a_quick_companion();
    let of_two_looks = signs.session.server.arrivals_within(seconds(15));
    assert_eq!(said_in(&of_two_looks), [""; 0]);

    signs.open.session.is_killed();

    assert_that_the_companion_ends_and_says(&[], within(17), &mut signs);
}

#[test]
fn a_list_that_does_not_come() {
    let mut signs = ListedSession::new().gets_a_quick_companion();
    assert_eq!(signs.session.server.next_arrival(), sign_of(S, IDLE));

    signs.session.agent.lists_with("exit 1");
    signs.open.session.is_killed();

    assert_that_the_companion_ends_and_says(&[], within(17), &mut signs);
}

#[test]
fn a_session_that_says_nothing_for_long() {
    let mut signs = ListedSession::new().timed();
    signs.is_listed_with("busy");

    let said = signs.says_from_to(0, 7_200);

    assert_eq!(said.len(), 25);
    assert!(said.iter().all(|(_, said)| *said == sign_of(S, WORKING)));
}

#[test]
fn the_end_of_a_process_that_has_a_note() {
    let mut signs = ListedSession::new().gets_a_quick_companion();
    assert_eq!(signs.session.server.next_arrival(), sign_of(S, IDLE));
    signs
        .session
        .server
        .answers_each_sign_with(Reply::of(500, ""));
    keeps_a_note_of_the_end_of_s(&signs.session.computer, signs.process());

    signs.open.session.ends();

    assert_that_the_companion_ends_and_says(
        &[sign_of(S, GONE), told_the_leaving_of(S)],
        within(27),
        &mut signs,
    );
}

#[test]
fn the_end_is_not_taken() {
    thread::scope(|scope| {
        for (reply, longest) in [
            (Reply::of(500, ""), within(17)),
            (Reply::silence(), within(17) + LONGEST_WAIT_FOR_AN_ANSWER),
        ] {
            scope.spawn(move || {
                let mut signs = ListedSession::answered_with(vec![Reply::taken(), reply])
                    .gets_a_quick_companion();
                assert_eq!(signs.session.server.next_arrival(), sign_of(S, IDLE));

                signs.open.session.is_killed();

                assert_that_the_companion_ends_and_says(&[sign_of(S, GONE)], longest, &mut signs);
            });
        }
    });
}
