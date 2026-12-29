#![cfg(test)]

use std::ops::Range;
use std::os::unix::process::CommandExt;
use std::thread;
use std::time::{Duration, Instant};

use hivemind::kept_questions::ToldEnd;

use crate::agent::TestAgent;
use crate::companions::ROOM_OF_A_BUSY_COMPUTER;
use crate::processes::wait_until;
use crate::quick_watcher::{
    assert_that_from_one_heartbeat_to_the_next_go, said_in, seconds, watching,
};
use crate::runs::{Started, watcher_on};
use crate::server::{
    Arrival, Replies, Reply, TestServer, heartbeat_of, told_the_end_of_the_question,
    told_the_end_of_the_session_of,
};
use crate::session::{P, Session, answered_with};
use crate::session_at_a_question::{
    DENIES, LONGEST_TIME_TO_AN_END, SessionAtAQuestion, assert_ended_with,
};
use crate::work::{ANOTHER_WORK, W, id_of};

const LONGER_THAN_SOME_LOOKS: Duration = Duration::from_secs(3);

impl SessionAtAQuestion {
    fn is_watched_by_the_clock_of_the_computer(&self) -> Started {
        let computer = &self.session.computer;
        watching(computer, watcher_on(computer, W).process_group(0))
    }
}

#[test]
fn the_hook_is_ended() {
    thread::scope(|scope| {
        for end in [
            |hook: Started| drop(hook.ended_by_the_signal_15()),
            Started::killed,
        ] {
            scope.spawn(move || {
                let waiting = SessionAtAQuestion::new();
                let hook = waiting.asks();
                let question = waiting.told_question();
                let _watcher = waiting.is_watched_by_the_clock_of_the_computer();

                end(hook);

                waiting.end_arrives_soon(&question, "null");
                assert_eq!(waiting.ends_within(LONGER_THAN_SOME_LOOKS), [""; 0]);
            });
        }
    });
}

#[test]
fn the_hook_still_runs() {
    let waiting = SessionAtAQuestion::new();
    let _watcher = waiting.session.is_watched();
    let _hook = waiting.asks();
    waiting.told_question();

    assert_eq!(waiting.ends_within(seconds(30)), [""; 0]);
}

#[test]
fn a_run_is_at_work() {
    let agent =
        TestAgent::that_starts_a_session_after("echo $$ | tell process\nsleep 20 > /dev/null");
    let waiting = SessionAtAQuestion::of(Session::of_a_server_that_goes_on_after(
        vec![Reply::with_another_work()],
        agent,
    ));
    let mut run = waiting.session.starts_to_take_work();
    waiting.session.agent.told("process");
    let _watcher = waiting.session.is_watched();
    let hook = waiting.asks();
    let question = waiting.told_question();

    hook.killed();

    waiting.end_arrives_soon(&question, "null");
    assert!(run.still_runs());
    let ran = run.ended();
    assert_eq!(ran.output, format!("{ANOTHER_WORK}\n"), "{}", ran.errors());
}

#[test]
fn a_command_is_at_work() {
    let slow = vec![Reply::taken_after(Duration::from_secs(9))];
    let waiting = SessionAtAQuestion::answered_with(slow);
    let _watcher = waiting.session.is_watched();
    let mut command = waiting.session.starts(&["link", W, P]);
    waiting.session.server.next_arrival();
    let hook = waiting.asks();
    let question = waiting.told_question();

    hook.killed();

    waiting.end_arrives_soon(&question, "null");
    assert!(command.still_runs());
    assert_eq!(command.ended().status, Some(0));
}

#[test]
fn the_watcher_waits_for_an_answer() {
    let held_back = Duration::from_secs(8);
    let waiting = SessionAtAQuestion::answered_with(Replies {
        to_heartbeats: vec![Reply::taken_after(held_back)],
        to_others: Vec::new(),
    });
    let _watcher = waiting.session.is_watched();
    let hook = waiting.asks();
    waiting.told_question();
    let heartbeat = waiting
        .session
        .server
        .arrivals_until(&heartbeat_of(W), seconds(75))
        .pop()
        .unwrap();

    hook.killed();

    let longest = held_back + LONGEST_TIME_TO_AN_END + ROOM_OF_A_BUSY_COMPUTER;
    let end = waiting.next_end_within(longest);
    let gone = end.at - heartbeat.at;
    assert!((held_back..longest).contains(&gone), "{gone:?}");
}

#[test]
fn an_end_that_cannot_be_written_down_as_told() {
    let waiting = SessionAtAQuestion::new();
    let _watcher = waiting.session.is_watched();
    let hook = waiting.asks();
    let question = waiting.told_question();
    waiting.cannot_write_the_file_of(&question);

    hook.killed();

    waiting.end_arrives_soon(&question, "null");
    assert_eq!(waiting.ends_within(seconds(75)), [""; 0]);
}

#[test]
fn nothing_watches_the_session_for_a_time() {
    let waiting = SessionAtAQuestion::new();
    waiting.session.is_watched().killed();
    let hook = waiting.asks();
    let question = waiting.told_question();
    hook.ended_by_the_signal_15();
    assert_eq!(waiting.ends_within(LONGER_THAN_SOME_LOOKS), [""; 0]);

    assert_eq!(waiting.session.takes_work().status, Some(0));

    waiting.end_arrives_soon(&question, "null");
}

#[test]
fn a_watcher_that_is_started_later_tells_no_end_again() {
    let waiting = SessionAtAQuestion::new();
    let first_watcher = waiting.session.is_watched();
    let hook = waiting.asks();
    let question = waiting.told_question();
    hook.killed();
    waiting.end_arrives_soon(&question, "null");
    wait_until("the end in the file", || {
        let kept = waiting.questions().read(&id_of(&question)).unwrap();
        kept.told == Some(ToldEnd::Null)
    });
    first_watcher.killed();

    let _second_watcher = waiting.session.is_watched();

    assert_eq!(waiting.ends_within(seconds(75)), [""; 0]);
}

#[test]
fn nothing_watches_the_session_after_the_end_of_its_work() {
    let waiting = SessionAtAQuestion::new();
    waiting.session.is_watched().killed();
    assert_eq!(waiting.session.ends_with("complete").status, Some(0));
    let hook = waiting.asks();
    waiting.told_question();
    hook.ended_by_the_signal_15();

    assert_eq!(waiting.session.takes_work().status, Some(0));

    assert_eq!(
        waiting.ends_within(LONGEST_TIME_TO_AN_END + ROOM_OF_A_BUSY_COMPUTER),
        [""; 0]
    );
}

#[test]
fn the_ends_are_not_taken() {
    let waiting = SessionAtAQuestion::new();
    let _watcher = waiting.is_watched_by_the_clock_of_the_computer();
    let hooks = [waiting.asks(), waiting.asks()];
    let questions = [waiting.told_question(), waiting.told_question()];
    for question in &questions {
        let silent = vec![Reply::silence(); 5];
        waiting.session.server.answers_the_ends_of(question, silent);
    }

    for hook in hooks {
        hook.killed();
    }

    let mut arrivals = waiting
        .session
        .server
        .arrivals_within(Duration::from_secs(170));
    arrivals.retain(|arrival| !arrival.asks_for_an_answer());
    let heartbeat = heartbeat_of(W);
    let [one, another] = if arrivals[0].said.contains(&questions[0]) {
        [&questions[0], &questions[1]]
    } else {
        [&questions[1], &questions[0]]
    }
    .map(|question| told_the_end_of_the_question(question, "null"));
    assert_eq!(
        said_in(&arrivals),
        [&one, &another, &heartbeat, &one, &heartbeat]
    );
    let first_two = arrivals[1].at - arrivals[0].at;
    assert!(first_two > Duration::from_secs(45), "{first_two:?}");
    let limits: Range<Duration> =
        Duration::from_secs(60)..Duration::from_secs(85) + ROOM_OF_A_BUSY_COMPUTER;
    assert_that_from_one_heartbeat_to_the_next_go(&limits, &arrivals);
}

#[test]
fn one_end_is_never_taken() {
    let taken = Reply::that_has_the_question();
    let waiting = SessionAtAQuestion::answered_with(vec![taken.clone(), taken, Reply::of(500, "")]);
    waiting.turns_the_answers_off();
    let questions = waiting.two_that_ended_at_the_same_moment();
    let _watcher = waiting.session.is_watched();
    let first = waiting.next_end_within(LONGEST_TIME_TO_AN_END + ROOM_OF_A_BUSY_COMPUTER);
    let (never_taken, others): (Vec<_>, Vec<_>) = questions
        .iter()
        .partition(|question| first.said.contains(*question));

    waiting
        .session
        .server
        .answers_the_ends_of(never_taken[0], answered_with(&[500; 50]));

    waiting.session.server.arrivals_until(
        &told_the_end_of_the_question(others[0], "null"),
        seconds(90) + ROOM_OF_A_BUSY_COMPUTER,
    );
}

#[test]
fn a_call_that_counts_while_the_server_holds_its_answer_to_the_end_back() {
    let waiting = SessionAtAQuestion::new();
    let _watcher = waiting.session.is_watched();
    let hook = waiting.asks();
    let question = waiting.told_question();
    waiting
        .session
        .server
        .answers_the_ends_of(&question, vec![Reply::taken_after(Duration::from_secs(5))]);
    waiting.session.server.web_says(r#""deny""#, &question);
    assert_ended_with(DENIES, &hook.ended());
    waiting.end_arrives_soon(&question, r#""deny""#);

    waiting.equal_call_ran("toolu_01");

    assert_eq!(
        waiting.ends_within(Duration::from_secs(5) + seconds(75)),
        [told_the_end_of_the_question(&question, "null")]
    );
    let kept = waiting.questions().read(&id_of(&question)).unwrap();
    assert_eq!(kept.calls, ["toolu_01"]);
    assert_eq!(kept.told, Some(ToldEnd::Null));
}

#[test]
fn the_server_stays_away() {
    let mut waiting = SessionAtAQuestion::answered_with(Replies {
        to_heartbeats: answered_with(&[500; 20]),
        to_others: [
            vec![Reply::that_has_the_question()],
            answered_with(&[500; 200]),
        ]
        .concat(),
    });
    let watcher = waiting.session.is_watched();
    let hook = waiting.asks();
    let question = waiting.told_question();

    hook.killed();
    waiting.open.is_killed();

    assert_eq!(watcher.ended().status, Some(0));
    let end = told_the_end_of_the_question(&question, "null");
    let arrivals = waiting.session.server.arrivals_within(Duration::ZERO);
    let ends = arrivals.iter().filter(|arrival| arrival.said == end);
    assert!(ends.count() >= 5, "{arrivals:#?}");
    let away = waiting.session.server.address();
    waiting.session.server = TestServer::that_goes_on_after(Replies::default());
    waiting
        .session
        .computer
        .replace_in_the_settings(&away, &waiting.session.server.address());
    assert_eq!(waiting.session.takes_work().status, Some(0));
    assert_eq!(
        waiting.ends_within(LONGEST_TIME_TO_AN_END + ROOM_OF_A_BUSY_COMPUTER),
        [""; 0]
    );
}

#[test]
fn the_session_is_stopped_at_a_question() {
    let mut waiting = SessionAtAQuestion::new();
    let watcher = waiting.session.is_watched();
    let hook = waiting.asks();
    let question = waiting.told_question();
    let twice_not = answered_with(&[500, 500]);
    waiting
        .session
        .server
        .answers_the_ends_of(&question, twice_not);

    hook.killed();
    waiting.open.is_killed();
    let stopped = Instant::now();

    assert_eq!(watcher.ended().status, Some(0));
    let gone = stopped.elapsed();
    assert!(
        gone < seconds(60) + ROOM_OF_A_BUSY_COMPUTER,
        "the watcher ended after {gone:?}"
    );
    let arrivals = waiting.session.server.arrivals_within(Duration::ZERO);
    let of_the_question: Vec<_> = arrivals
        .iter()
        .filter(|arrival| arrival.tells_the_end_of_a_question())
        .cloned()
        .collect();
    let end = told_the_end_of_the_question(&question, "null");
    assert_eq!(said_in(&of_the_question), [&end; 3]);
    let of_the_session = |arrival: &Arrival| arrival.said == told_the_end_of_the_session_of(W);
    assert!(arrivals.iter().any(of_the_session), "{arrivals:#?}");
}
