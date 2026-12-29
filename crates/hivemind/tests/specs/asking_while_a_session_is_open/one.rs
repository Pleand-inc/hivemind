#![cfg(test)]

use std::time::Duration;

use crate::companions::{Accompanied, OpenSession, companion_with_the_number, quick_companion_on};
use crate::quick_watcher::said_in;
use crate::runs::{Ran, ran_with};
use crate::server::ASKED_FOR_A_WORK;
use crate::session::Session;

const TIME_FOR_A_ROUND: Duration = Duration::from_secs(5);

fn companion_that_ends_on(session: &Session, number: &str) -> Ran {
    ran_with(&mut companion_with_the_number(&session.computer, number))
}

#[test]
fn two_companions_at_once() {
    let session = Session::that_waits_for_a_work();
    let mut open = Accompanied::on(&session.computer);
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);

    let second = companion_that_ends_on(&session, &open.session.number());

    let errors = second.errors();
    assert_eq!(second.status, Some(1), "{errors}");
    assert!(
        second.lasted < Duration::from_secs(2),
        "{:?}",
        second.lasted
    );
    assert!(errors.contains("has a companion already"), "{errors}");
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    assert!(open.has_its_companion());
}

#[test]
fn a_companion_after_one_that_was_killed() {
    let session = Session::that_waits_for_a_work();
    let mut open = Accompanied::quickly_on(&session.computer);
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);
    open.loses_its_companion();

    let mut again = quick_companion_on(&session.computer, &open.session.process);
    let mut again = OpenSession::new().accompanied_by(&mut again);

    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);
    assert!(again.has_its_companion());
}

#[test]
fn a_process_that_is_not_there() {
    let session = Session::that_waits_for_a_work();
    let mut ended = OpenSession::new();
    ended.ends();

    for number in [ended.number(), u32::MAX.to_string()] {
        let ran = companion_that_ends_on(&session, &number);

        let errors = ran.errors();
        assert_eq!(ran.status, Some(1), "{errors}");
        assert!(
            errors.contains(&format!("No process with the number {number} is there")),
            "{errors}"
        );
    }
    let no_number = companion_that_ends_on(&session, "x");

    assert_eq!(no_number.status, Some(2), "{}", no_number.errors());
    let arrivals = session.server.arrivals_within(TIME_FOR_A_ROUND);
    assert_eq!(said_in(&arrivals), [""; 0]);
}
