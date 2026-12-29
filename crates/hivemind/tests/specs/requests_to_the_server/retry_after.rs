#![cfg(test)]

use std::iter;
use std::thread;
use std::time::Duration;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::companions::{Accompanied, within_a_pause_of};
use crate::computer::address_with;
use crate::processes::{LONGEST_WAIT, kill};
use crate::quick_watcher::{heartbeats_in, said_in, seconds};
use crate::server::{
    ASKED_FOR_A_WORK, Arrival, Replies, Reply, heartbeat_of, told_a_pull_request_of,
    told_a_session_of, told_as_completed, told_as_failed, told_the_end_of_the_session_of,
};
use crate::session::{P, Session};
use crate::timed_rounds::TimedRounds;
use crate::work::{ANOTHER_WORK, ANSWER_WITH_W, ANSWER_WITHOUT_A_WORK, W, answer_with_the_work};

const BOUNDS: [(&str, u64); 5] = [
    ("0", 1),
    ("1", 1),
    ("3600", 3_600),
    ("3601", 3_600),
    ("99999999999999999999", 3_600),
];
const OF_ANOTHER_FORM: [&str; 6] = [
    "Fri, 31 Dec 2027 23:59:59 GMT",
    "-5",
    "+5",
    "1.5",
    "5 s",
    "",
];

fn session_answered(replies: Vec<Reply>) -> Session {
    Session::of_a_server_that_goes_on_after(replies, TestAgent::that_starts_a_session())
}

fn without_a_work_and(retry_after: &str) -> Reply {
    Reply::with_retry_after(retry_after, 200, ANSWER_WITHOUT_A_WORK)
}

fn assert_that_the_question_comes_again_after(pause: u64, answer: Reply) {
    let session = session_answered(vec![answer]);
    let _open = Accompanied::quickly_on(&session.computer);

    let [first, second] = [(); 2].map(|()| session.next_question());

    let gone = second.at - first.at;
    assert!(
        within_a_pause_of(pause).contains(&gone),
        "{pause}: {gone:?}"
    );
}

#[test]
fn a_longer_and_a_shorter_pause() {
    thread::scope(|scope| {
        scope.spawn(|| assert_that_the_question_comes_again_after(60, without_a_work_and("60")));
        scope.spawn(|| assert_that_the_question_comes_again_after(3, without_a_work_and("3")));
    });
}

#[test]
fn a_server_that_cannot_answer_now() {
    let to_the_question = session_answered(vec![Reply::with_retry_after("3", 503, "")]);
    let to_a_step = session_answered(vec![Reply::with_retry_after("3", 429, "")]);
    to_a_step.computer.kept_pull_requests_of(W, 1);

    for session in [to_the_question, to_a_step] {
        TimedRounds::of(session).assert_that_rounds_are_followed_by_pauses_of(&[3, 30]);
    }
}

#[test]
fn a_round_that_goes_on_after_the_answer() {
    let session = session_answered(vec![
        Reply::with_retry_after("3", 200, ANSWER_WITH_W),
        Reply::silence(),
    ]);
    session.computer.allows_at_work(2);
    let step = told_a_session_of(W);

    let _open = Accompanied::quickly_on(&session.computer);

    let given_up = Duration::from_secs(10);
    let [first, second] = [(); 2].map(|()| {
        session
            .server
            .arrivals_until(&step, LONGEST_WAIT)
            .pop()
            .unwrap()
    });
    let end_of_the_round = first.at + given_up;
    let gone = second.at - end_of_the_round;
    assert!(within_a_pause_of(3).contains(&gone), "{gone:?}");
}

#[test]
fn the_bounds() {
    for (retry_after, pause) in BOUNDS {
        println!("{retry_after}");
        TimedRounds::of(session_answered(vec![without_a_work_and(retry_after)]))
            .assert_that_rounds_are_followed_by_pauses_of(&[pause]);
    }
}

#[test]
fn several_answers_in_one_round() {
    for (to_the_step, to_the_question, pause) in [
        (
            Reply::with_retry_after("60", 204, ""),
            without_a_work_and("3"),
            3,
        ),
        (
            Reply::with_retry_after("3", 204, ""),
            Reply::without_a_work(),
            30,
        ),
    ] {
        let session = session_answered(vec![to_the_step, to_the_question]);
        session.computer.kept_pull_requests_of(W, 1);

        TimedRounds::of(session).assert_that_rounds_are_followed_by_pauses_of(&[pause]);
    }
}

#[test]
fn values_of_another_form() {
    for retry_after in OF_ANOTHER_FORM {
        println!("{retry_after:?}");
        TimedRounds::of(session_answered(vec![without_a_work_and(retry_after)]))
            .assert_that_rounds_are_followed_by_pauses_of(&[30]);
        TimedRounds::of(session_answered(vec![
            Reply::of(500, ""),
            Reply::with_retry_after(retry_after, 500, ""),
        ]))
        .assert_that_rounds_are_followed_by_pauses_of(&[60, 120]);
    }
}

fn assert_that_the_pause_since_goes_on(first: &Arrival, session: &Session) {
    let next = session.next_question();
    let gone = next.at - first.at;
    assert!(within_a_pause_of(30).contains(&gone), "{gone:?}");
}

#[test]
fn an_answer_to_a_run_or_a_command() {
    for (status, answer) in [(200, ANSWER_WITHOUT_A_WORK), (204, "")] {
        let session = session_answered(vec![
            Reply::without_a_work(),
            Reply::with_retry_after("600", status, answer),
        ]);
        session.computer.allows_at_work(3);
        session.computer.told_the_start_of(W, State::Started);
        let _open = Accompanied::quickly_on(&session.computer);
        let first = session.next_question();
        session.computer.waits_for_the_end_of_the_round();

        let (ran, said) = if status == 200 {
            (session.takes_work(), ASKED_FOR_A_WORK.to_owned())
        } else {
            (session.links(P), told_a_pull_request_of(W, P))
        };

        assert_eq!(ran.status, Some(0), "{}", ran.errors());
        assert_eq!(session.server.next_arrival(), said);
        assert_that_the_pause_since_goes_on(&first, &session);
    }
}

#[test]
fn an_answer_to_the_watcher() {
    let session = session_answered(vec![
        Reply::without_a_work(),
        Reply::with_retry_after("600", 204, ""),
    ]);
    session.computer.allows_at_work(3);
    let process = session.agent.leaves_a_session();
    session.computer.holds_a_session_of(W, process);
    let _watcher = session.is_watched();
    kill(&session.agent.process_of_the_session());
    thread::sleep(seconds(15));

    let _open = Accompanied::quickly_on(&session.computer);

    let first = session.next_question();
    let end = told_the_end_of_the_session_of(W);
    let arrivals = session.server.arrivals_until(&end, seconds(29));
    assert_eq!(said_in(&arrivals), [&end]);
    assert_that_the_pause_since_goes_on(&first, &session);
}

fn late(status: u16, body: &str) -> Reply {
    Reply::with_retry_after("3600", status, body)
}

fn assert_that_a_heartbeat_comes_each_minute(work: &str, arrivals: &[Arrival]) {
    let heartbeats: Vec<_> = heartbeats_in(arrivals)
        .into_iter()
        .filter(|arrival| arrival.said == heartbeat_of(work))
        .collect();
    assert!(heartbeats.len() >= 2, "{work}: {arrivals:#?}");
    for pair in heartbeats.windows(2) {
        let gone = pair[1].at - pair[0].at;
        let limits = Duration::from_secs(58)..Duration::from_secs(75);
        assert!(limits.contains(&gone), "{work}: {gone:?}");
    }
}

#[test]
fn a_run_a_command_and_the_watcher() {
    let session = Session::not_started_yet_and_answered_with(Replies {
        to_heartbeats: iter::repeat_with(|| late(204, "")).take(20).collect(),
        to_others: vec![
            late(200, ANSWER_WITHOUT_A_WORK),
            late(200, ANSWER_WITH_W),
            late(204, ""),
            late(204, ""),
            late(204, ""),
            late(200, &answer_with_the_work(ANOTHER_WORK)),
            late(204, ""),
            late(500, ""),
            late(204, ""),
        ],
    });
    let _open = Accompanied::on(&session.computer);
    session.next_question();
    session.computer.waits_for_the_end_of_the_round();

    let of_w = [
        session.takes_work(),
        session.links(&address_with(1)),
        session.ends_with("complete"),
    ];
    let of_the_second = session.takes_work();
    let not_taken = session.runs(&["fail", ANOTHER_WORK]);

    for ran in of_w.iter().chain([&of_the_second]) {
        assert_eq!(ran.status, Some(0), "{}", ran.errors());
    }
    assert_eq!(not_taken.status, Some(1), "{}", not_taken.errors());
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [
            ASKED_FOR_A_WORK,
            &told_a_session_of(W),
            &told_a_pull_request_of(W, &address_with(1)),
            &told_as_completed(W),
            ASKED_FOR_A_WORK,
            &told_a_session_of(ANOTHER_WORK),
            &told_as_failed(ANOTHER_WORK),
        ]
    );
    let again = told_as_failed(ANOTHER_WORK);
    let mut arrivals = session
        .server
        .arrivals_until(&again, Duration::from_secs(75));
    arrivals.extend(session.server.arrivals_within(Duration::from_secs(75)));
    for work in [W, ANOTHER_WORK] {
        assert_that_a_heartbeat_comes_each_minute(work, &arrivals);
    }
    assert_eq!(heartbeats_in(&arrivals).len() + 1, arrivals.len());
}
