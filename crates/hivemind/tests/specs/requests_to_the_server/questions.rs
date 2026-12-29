#![cfg(test)]

use hivemind::identifier::Identifier;

use super::steps::{NAMES_OF_THE_HEADERS, name_of_this_computer, names_of_the_headers_of};
use crate::processes::LONGEST_WAIT;
use crate::server::{Reply, asked_for_the_answer_to};
use crate::session_at_a_question::{
    ALLOWS, INPUT, LONGER_THAN_SOME_REQUESTS, SessionAtAQuestion, assert_ended_with,
    assert_that_it_waits_and_printed_nothing, body_with_the_identifier_alone, event, event_with,
    input_of, question_in,
};
use crate::work::{KEY, W};

const MOST_BYTES_OF_AN_INPUT: usize = 65_536;

fn end_of_a_body_with(input: &str, cut: bool) -> String {
    let input = serde_json::to_string(input).unwrap();
    format!(r#","tool":"Bash","input":{input},"cut":{cut}}}"#)
}

#[test]
fn the_requests_of_a_question() {
    let waiting =
        SessionAtAQuestion::whose_question_was_taken_before(vec![Reply::with_the_answer(
            r#""allow""#,
        )]);
    let address = waiting.session.server.address();
    waiting
        .session
        .computer
        .replace_in_the_settings(&address, &format!("{address}/hivemind"));

    let _watcher = waiting.session.is_watched();

    assert_ended_with(ALLOWS, &waiting.asks().ended());

    waiting.next_end_within(LONGEST_WAIT);
    let seen = waiting.session.server.seen();
    let [telling, asking, ending] = &seen.requests[..] else {
        panic!("{:#?}", seen.said())
    };
    let question = question_in(&telling.body);
    assert!(Identifier::of(&question).is_some(), "{question}");
    assert_eq!(
        telling.line,
        format!("POST /hivemind/works/{W}/questions HTTP/1.1")
    );
    assert_eq!(
        telling.body,
        format!(r#"{{"question":"{question}""#) + &end_of_a_body_with(INPUT, false)
    );
    assert_eq!(telling.header("content-type"), Some("application/json"));
    assert_eq!(names_of_the_headers_of(telling), NAMES_OF_THE_HEADERS);
    assert_eq!(
        asking.line,
        format!("GET /hivemind/works/{W}/questions/{question} HTTP/1.1")
    );
    assert_eq!(asking.body, "");
    assert_eq!(
        names_of_the_headers_of(asking),
        ["accept", "authorization", "host", "user-agent"]
    );
    assert_eq!(
        ending.line,
        format!("POST /hivemind/works/{W}/questions/{question}/end HTTP/1.1")
    );
    assert_eq!(ending.body, r#"{"answer":"allow"}"#);
    assert_eq!(ending.header("content-type"), Some("application/json"));
    assert_eq!(names_of_the_headers_of(ending), NAMES_OF_THE_HEADERS);
    for request in [telling, asking, ending] {
        assert_eq!(request.header("authorization"), Some("Bearer k-3f9a"));
        let others = request
            .headers
            .iter()
            .filter(|(name, _)| name != "authorization")
            .map(|(_, value)| value)
            .chain([&request.line, &request.body]);
        for text in others {
            for left_out in [KEY, "7c5dcf5d", "/srv/projects", &name_of_this_computer()] {
                assert!(!text.contains(left_out), "{text}");
            }
        }
    }
}

#[test]
fn the_edge_of_an_input() {
    let whole = input_of(MOST_BYTES_OF_AN_INPUT);
    let longer = input_of(MOST_BYTES_OF_AN_INPUT + 1);
    let before_a_character = r#"{"command":""#.to_owned()
        + &"a".repeat(MOST_BYTES_OF_AN_INPUT - 2 - r#"{"command":""#.len());
    let with_a_character_at_the_edge = format!(r#"{before_a_character}한"}}"#);
    for (input, sent, cut) in [
        (&whole, whole.as_str(), false),
        (&longer, longer.strip_suffix('}').unwrap(), true),
        (&with_a_character_at_the_edge, &before_a_character, true),
    ] {
        let waiting = SessionAtAQuestion::new();
        let hook = waiting.asks_for(&event_with("Bash", input));

        let telling = waiting.next_telling();

        assert!(
            telling.ends_with(&end_of_a_body_with(sent, cut)),
            "{cut}: {} bytes",
            telling.len()
        );
        assert_that_it_waits_and_printed_nothing(hook);
    }
}

#[test]
fn an_event_without_an_input() {
    for event in [
        event_with("Bash", "null"),
        event().replace("tool_input", "input"),
    ] {
        let waiting = SessionAtAQuestion::new();
        let hook = waiting.asks_for(&event);

        let telling = waiting.next_telling();

        assert!(
            telling.ends_with(&end_of_a_body_with("{}", false)),
            "{telling}"
        );
        assert_that_it_waits_and_printed_nothing(hook);
    }
}

#[test]
fn the_longest_name_of_a_tool() {
    let tool = "한".repeat(200);
    let waiting = SessionAtAQuestion::new();
    let hook = waiting.asks_for(&event_with(&tool, INPUT));

    let telling = waiting.next_telling();

    let rest = end_of_a_body_with(INPUT, false).replace("Bash", &tool);
    assert!(telling.ends_with(&rest), "{telling}");
    assert_that_it_waits_and_printed_nothing(hook);
}

#[test]
fn a_name_of_a_tool_that_is_too_long_or_empty() {
    for event in [
        event_with(&"a".repeat(201), INPUT),
        event_with("", INPUT),
        event().replace("tool_name", "name"),
    ] {
        let waiting = SessionAtAQuestion::new();
        let hook = waiting.asks_for(&event);

        let telling = waiting.next_telling();

        assert_eq!(
            telling,
            body_with_the_identifier_alone(&question_in(&telling))
        );
        let after_it = waiting.requests_within(LONGER_THAN_SOME_REQUESTS);
        assert_eq!(after_it, [""; 0]);
        assert_that_it_waits_and_printed_nothing(hook);
    }
}

#[test]
fn the_server_has_the_question() {
    for (status, body) in [(200, r#"{"answer":"allow"}"#), (204, ""), (299, "")] {
        let waiting =
            SessionAtAQuestion::answered_with(vec![Reply::with_retry_after("1", status, body)]);
        let hook = waiting.asks();
        let question = waiting.told_question();

        let after_it = waiting.requests_within(LONGER_THAN_SOME_REQUESTS);

        assert!(after_it.len() > 1, "{status}: {after_it:#?}");
        for said in after_it {
            assert_eq!(said, asked_for_the_answer_to(&question), "{status}");
        }
        assert_that_it_waits_and_printed_nothing(hook);
    }
}

#[test]
fn the_server_refuses_the_question() {
    for status in [409, 404, 400] {
        let waiting = SessionAtAQuestion::answered_with(vec![Reply::with_retry_after(
            "1",
            status,
            r#"{"answer":"allow"}"#,
        )]);

        let ran = waiting.asks().ended();

        assert_ended_with("", &ran);
        let said = waiting.session.server.seen().said();
        assert_eq!(said.len(), 1, "{status}: {said:#?}");
    }
}

#[test]
fn the_server_fails_at_a_question() {
    let waiting = SessionAtAQuestion::answered_with(vec![
        Reply::with_retry_after("1", 500, ""),
        Reply::with_retry_after("1", 401, ""),
        Reply::with_retry_after("1", 302, ""),
        Reply::silence(),
        Reply::that_has_the_question(),
    ]);
    let hook = waiting.asks();

    let first = waiting.next_telling();

    for _ in 0..4 {
        assert_eq!(waiting.session.server.next_arrival(), first);
    }
    for said in waiting.requests_within(LONGER_THAN_SOME_REQUESTS) {
        assert_eq!(said, asked_for_the_answer_to(&question_in(&first)));
    }
    assert_that_it_waits_and_printed_nothing(hook);
}
