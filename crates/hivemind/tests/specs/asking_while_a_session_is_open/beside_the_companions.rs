#![cfg(test)]

use std::time::Duration;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::companions::{Accompanied, within_a_pause_of};
use crate::processes::LONGEST_WAIT;
use crate::quick_watcher::{said_in, seconds};
use crate::runs::{Ran, sessions_listed_on};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, told_a_pull_request_of, told_a_session_of, told_as_completed,
    told_as_failed,
};
use crate::session::{P, Session};
use crate::work::{ANOTHER_WORK, W};

fn assert_ended_well_within_5_seconds(ran: &Ran) {
    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    assert!(ran.lasted < Duration::from_secs(5), "{:?}", ran.lasted);
}

#[test]
fn a_person_takes_a_work_in_a_pause() {
    let session = Session::that_waits_for_a_work();
    session.computer.allows_at_work(2);
    let _open = Accompanied::quickly_on(&session.computer);
    let first = session.next_question();
    session.computer.waits_for_the_end_of_the_round();
    session.server.gets(Reply::with_w());

    let run = session.takes_work();

    assert_ended_well_within_5_seconds(&run);
    assert_eq!(run.output, format!("{W}\n"));
    let step = told_a_session_of(W);
    let of_the_run = session.server.arrivals_until(&step, LONGEST_WAIT);
    assert_eq!(said_in(&of_the_run), [ASKED_FOR_A_WORK, &step]);
    let gone = session.next_question().at - first.at;
    assert!(within_a_pause_of(30).contains(&gone), "{gone:?}");
}

#[test]
fn a_session_tells_a_step_in_a_pause() {
    let session = Session::that_waits_for_a_work();
    session
        .computer
        .told_the_start_of(ANOTHER_WORK, State::Started);
    session.server.gets(Reply::with_w());
    let _open = Accompanied::on(&session.computer);
    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);

    let before_the_end = [session.runs(&["show", W]), session.links(P)];
    let listed = sessions_listed_on(&session.computer);
    let ends = [
        session.ends_with("complete"),
        session.runs(&["fail", ANOTHER_WORK]),
    ];

    for ran in before_the_end.iter().chain([&listed]).chain(&ends) {
        assert_ended_well_within_5_seconds(ran);
    }
    assert!(listed.output.starts_with(W), "{}", listed.output);
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [
            told_a_pull_request_of(W, P),
            told_as_completed(W),
            told_as_failed(ANOTHER_WORK)
        ]
    );
}

#[test]
fn a_run_is_at_work_when_the_pause_is_over() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::without_a_work(), Reply::with_w()],
        TestAgent::that_starts_a_session_after("sleep 9"),
    );
    session.computer.allows_at_work(2);
    let _open = Accompanied::quickly_on(&session.computer);
    session.next_question();
    session.computer.waits_for_the_end_of_the_round();

    let run = session.takes_work();

    assert_eq!(run.status, Some(0), "{}", run.errors());
    assert!(run.lasted > seconds(43), "{:?}", run.lasted);
    let step = told_a_session_of(W);
    let of_the_run = session.server.arrivals_until(&step, LONGEST_WAIT);
    assert_eq!(said_in(&of_the_run), [ASKED_FOR_A_WORK, &step]);
    let of_the_round = session.next_question();
    let gone = of_the_round.at - of_the_run[1].at;
    assert!(gone < within_a_pause_of(0).end, "{gone:?}");
}
