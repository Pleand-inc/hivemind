#![cfg(test)]

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use super::told_the_leaving_of;
use crate::bridges::{
    ArchivedSession, T, assert_has_no_note_of_an_end, assert_lets_go_of_t, is_told_the_end_of_t,
    opened_through_a_bridge, waits_for_a_sign_of_t, with_the_signs_of_t_in, without_works_answered,
};
use crate::companions::{ROOM_OF_A_BUSY_COMPUTER, companion_on, quick_companion_on};
use crate::following_a_cleared_session::{
    HOLDS_MOVE_THE_BUTTON, R, beginning_after_a_clear, cleared,
};
use crate::holding_work::left_behind::files_in;
use crate::server::Reply;
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{GONE, sign_of};

const FIRST_MOMENT_OF_THE_LEAVING: Duration = Duration::from_secs(10);
const LAST_MOMENT_OF_THE_LEAVING: Duration = Duration::from_secs(22);

#[test]
fn a_session_is_archived() {
    let session = without_works_answered(Vec::new());
    let open = opened_through_a_bridge();
    let mut companion = companion_on(&session.computer, &open.process);
    let mut archived = ArchivedSession {
        open: open.accompanied_by(&mut companion),
        session,
    };

    archived.ends_with_other();

    let ended = Instant::now();
    let arrival = archived.session.server.next();
    let waited = arrival.at - ended;
    assert_eq!(arrival.said, told_the_leaving_of(T));
    assert!(waited > FIRST_MOMENT_OF_THE_LEAVING, "{waited:?}");
    assert!(
        waited < LAST_MOMENT_OF_THE_LEAVING + ROOM_OF_A_BUSY_COMPUTER,
        "{waited:?}"
    );
    assert_eq!(
        archived.leavings_until_the_companion_ended(),
        Vec::<String>::new()
    );
    assert_has_no_note_of_an_end(&archived.session.computer);
}

#[test]
fn an_archive_after_a_clear() {
    let session = without_works_answered(vec![Reply::of(200, HOLDS_MOVE_THE_BUTTON)]);
    let mut archived = ArchivedSession::before_its_end(session);
    cleared(S, &mut archived.hook());
    beginning_after_a_clear(T, &mut archived.hook()).ended();

    archived.ends_with_other();

    assert_lets_go_of_t(&archived.leavings_until_the_companion_ended());
}

#[test]
fn an_archive_after_two_clears_that_did_not_go_through() {
    let session = without_works_answered(vec![Reply::of(500, "")]);
    let mut archived = ArchivedSession::before_its_end(session);
    for earlier in [S, R] {
        cleared(earlier, &mut archived.hook());
    }

    archived.ends_with_other();

    assert_eq!(
        archived.leavings_until_the_companion_ended(),
        [T, R, S].map(told_the_leaving_of)
    );
    let notes = fs::read_dir(archived.session.computer.folder().join("cleared")).unwrap();
    assert_eq!(notes.count(), 2);
}

fn leavings_that_are_not_taken(replies: Vec<Reply>, has_a_key: bool) -> usize {
    let session = without_works_answered(replies);
    let mut archived = ArchivedSession::before_its_end(session);
    let computer = &archived.session.computer;
    computer.waits_for_the_end_of_the_round();
    if !has_a_key {
        fs::remove_file(computer.key_file()).unwrap();
    }
    let mut before = files_in(&computer.folder());
    before.remove(&computer.lock_of_the_companion_of(archived.process()));

    archived.ends_with_other();

    let leavings = archived.leavings_until_the_companion_ended();
    assert!(leavings.iter().all(|said| *said == told_the_leaving_of(T)));
    let mut after = files_in(&archived.session.computer.folder());
    after.remove(&archived.session.computer.folder().join("ended"));
    assert_eq!(
        after.into_keys().collect::<Vec<_>>(),
        before.into_keys().collect::<Vec<_>>()
    );
    leavings.len()
}

#[test]
fn the_leaving_of_an_archived_session_is_not_taken() {
    thread::scope(|scope| {
        for (replies, has_a_key, count) in [
            (vec![Reply::of(500, "")], true, 1),
            (vec![Reply::silence()], true, 1),
            (Vec::new(), false, 0),
        ] {
            scope.spawn(move || {
                assert_eq!(leavings_that_are_not_taken(replies, has_a_key), count);
            });
        }
    });
}

#[test]
fn an_archive_while_everything_is_off() {
    let session = without_works_answered(Vec::new());
    session
        .computer
        .replace_in_the_settings(r#""take":false"#, r#""take":false,"remind":false"#);
    let mut archived = ArchivedSession::before_its_end(session);

    archived.ends_with_other();

    assert_eq!(
        archived.session.server.next_arrival(),
        told_the_leaving_of(T)
    );
    assert_eq!(
        archived.leavings_until_the_companion_ended(),
        Vec::<String>::new()
    );
}

#[test]
fn an_archive_while_the_signs_are_on() {
    let open = opened_through_a_bridge();
    let session = with_the_signs_of_t_in(&open.process);
    let mut companion = quick_companion_on(&session.computer, &open.process);
    let mut open = open.accompanied_by(&mut companion);
    waits_for_a_sign_of_t(&session);

    is_told_the_end_of_t(&session.computer, &open.session.process);
    open.session.ends();

    assert_eq!(session.server.next_arrival(), sign_of(T, GONE));
    assert_eq!(session.server.next_arrival(), told_the_leaving_of(T));
}
