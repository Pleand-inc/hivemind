#![cfg(test)]

use std::time::{Duration, SystemTime};

use hivemind::moment::millisecond_of;

use super::{assert_that_w_is_started_after, errors_of_a_run_that_gets_no_work_from};
use crate::agent::TestAgent;
use crate::runs::{computer_of, ran_on};
use crate::server::{ASKED_FOR_A_WORK, Reply, TestServer, told_a_failed_start_of};
use crate::work::{ANSWER_WITH_W, KEY, W, answer_with_w_held_for};

const LARGEST_ANSWER: usize = 1_000_000;

fn answer_with_w_of(length: usize) -> String {
    let padding = " ".repeat(length - ANSWER_WITH_W.len());
    format!("{ANSWER_WITH_W}{padding}")
}

#[test]
fn one_work() {
    assert_that_w_is_started_after(Reply::with_w());
}

#[test]
fn no_work() {
    let server = TestServer::with(vec![Reply::without_a_work()]);
    let agent = TestAgent::that_starts_a_session();

    ran_on(&computer_of(&server, &agent));

    assert_eq!(agent.works_started(), [""; 0]);
    assert_eq!(server.seen().said(), [ASKED_FOR_A_WORK]);
}

#[test]
fn fields_that_the_spec_does_not_name() {
    let answer = ANSWER_WITH_W
        .replace(r#"{"work""#, r#"{"queue":[1,{"a":null}],"work""#)
        .replace(r#""asks""#, r#""title":"Button","asks""#);

    assert_that_w_is_started_after(Reply::of(200, &answer));
}

#[test]
fn the_longest_hold() {
    assert_that_w_is_started_after(Reply::of(200, &answer_with_w_held_for(u64::MAX)));
}

#[test]
fn the_shortest_hold() {
    let server = TestServer::with(vec![
        Reply::of(200, &answer_with_w_held_for(0)),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);

    ran_on(&computer);

    assert!(computer.record_file(W).exists());
    assert_eq!(agent.works_started(), [""; 0]);
    assert_eq!(
        server.seen().said(),
        [
            ASKED_FOR_A_WORK,
            &told_a_failed_start_of(W, "hold-too-short")
        ]
    );
}

fn answer_with_w_that_ends_after(seconds: &str) -> String {
    ANSWER_WITH_W.replace(
        r#""asks""#,
        &format!(r#""endsAfterSeconds":{seconds},"asks""#),
    )
}

#[test]
fn the_longest_and_the_shortest_time_of_a_session() {
    for seconds in ["18446744073709551615", "1"] {
        assert_that_w_is_started_after(Reply::of(200, &answer_with_w_that_ends_after(seconds)));
    }
}

#[test]
fn a_time_of_a_session_that_is_not_of_the_form() {
    for seconds in [
        "0",
        "-1",
        "1.5",
        r#""3600""#,
        "null",
        "18446744073709551616",
    ] {
        errors_of_a_run_that_gets_no_work_from(Reply::of(
            200,
            &answer_with_w_that_ends_after(seconds),
        ));
    }
}

#[test]
fn a_work_that_is_given_once_more_with_another_time() {
    let server = TestServer::with(vec![
        Reply::of(200, &answer_with_w_that_ends_after("3600")),
        Reply::taken(),
        Reply::of(200, &answer_with_w_that_ends_after("60")),
        Reply::taken(),
        Reply::with_w(),
        Reply::taken(),
    ]);
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_of(&server, &agent);
    let hour = Duration::from_hours(1);
    let earliest = millisecond_of(SystemTime::now() + hour);
    assert_eq!(ran_on(&computer).status, Some(0));
    let latest = millisecond_of(SystemTime::now() + hour);
    let first = computer.record_of(W).ends_at.unwrap();
    assert!((earliest..=latest).contains(&first));

    for _ in 0..2 {
        ran_on(&computer);

        assert_eq!(computer.record_of(W).ends_at, Some(first));
    }
    assert_eq!(server.seen().requests.len(), 6);
    assert_eq!(agent.works_started(), [W]);
}

#[test]
fn another_status() {
    for status in [201, 401, 404, 500] {
        let errors = errors_of_a_run_that_gets_no_work_from(Reply::of(status, ANSWER_WITH_W));

        assert!(errors.contains(&status.to_string()), "{errors}");
    }
}

#[test]
fn a_body_that_is_no_answer() {
    for body in [
        "",
        "no JSON",
        r#"{"work":null"#,
        "{}",
        "null",
        "[null]",
        r#"{"work":[]}"#,
        r#"{"work":"none"}"#,
        r#"{"work":["0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11","session",300,"Move"]}"#,
    ] {
        errors_of_a_run_that_gets_no_work_from(Reply::of(200, body));
    }
}

#[test]
fn a_work_that_is_not_of_the_form() {
    let id = format!(r#""id":"{W}""#);
    let asks = r#""asks":"Move the button to the left""#;
    for (part, other) in [
        (format!("{id},").as_str(), String::new()),
        (r#""kind":"session","#, String::new()),
        (r#""heldForSeconds":300,"#, String::new()),
        (&format!(",{asks}"), String::new()),
        (W, "../../settings".to_owned()),
        (W, W.to_uppercase()),
        (W, W.replace('-', "")),
        (r#""session""#, r#""check""#.to_owned()),
        ("300", "-1".to_owned()),
        ("300", "1.5".to_owned()),
        ("300", r#""300""#.to_owned()),
        ("300", "18446744073709551616".to_owned()),
        (asks, r#""asks":"""#.to_owned()),
        (asks, r#""asks":7"#.to_owned()),
    ] {
        let answer = ANSWER_WITH_W.replace(part, &other);
        assert_ne!(answer, ANSWER_WITH_W);

        errors_of_a_run_that_gets_no_work_from(Reply::of(200, &answer));
    }
}

#[test]
fn a_body_that_is_too_large() {
    assert_that_w_is_started_after(Reply::of(200, &answer_with_w_of(LARGEST_ANSWER)));

    errors_of_a_run_that_gets_no_work_from(Reply::of(200, &answer_with_w_of(LARGEST_ANSWER + 1)));
}

#[test]
fn a_refusal_repeats_neither_the_key_nor_what_the_server_wrote() {
    for body in [
        KEY.to_owned(),
        format!(r#"{{"work":"{KEY}"}}"#),
        ANSWER_WITH_W.replace(W, KEY),
        ANSWER_WITH_W.replace(r#""session""#, &format!("\"{KEY}\"")),
    ] {
        let errors = errors_of_a_run_that_gets_no_work_from(Reply::of(200, &body));

        assert!(!errors.contains(KEY), "{errors}");
    }
}
