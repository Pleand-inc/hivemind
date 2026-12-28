#![cfg(test)]

use hivemind::requests::{Failure, Work};

use super::{ANSWER_WITH_W, KEY, W, asked_with};
use crate::server::Reply;

const LARGEST_ANSWER: usize = 1_000_000;

fn work_in(body: &str) -> Work {
    asked_with(Reply::of(200, body)).0.unwrap().unwrap()
}

fn refusal_of(reply: Reply) -> Failure {
    let (result, seen) = asked_with(reply);
    assert_eq!(seen.requests.len(), 1);
    result.unwrap_err()
}

fn answer_with_w_of(length: usize) -> String {
    let padding = " ".repeat(length - ANSWER_WITH_W.len());
    format!("{ANSWER_WITH_W}{padding}")
}

#[test]
fn one_work() {
    let work = work_in(ANSWER_WITH_W);

    assert_eq!(work.id.text(), W);
    assert_eq!(work.held_for_seconds, 300);
    assert_eq!(work.asks, "Move the button to the left");
}

#[test]
fn no_work() {
    let (result, seen) = asked_with(Reply::of(200, r#"{"work":null}"#));

    assert!(result.unwrap().is_none());
    assert_eq!(seen.requests.len(), 1);
}

#[test]
fn fields_that_the_spec_does_not_name() {
    let answer = ANSWER_WITH_W
        .replace(r#"{"work""#, r#"{"queue":[1,{"a":null}],"work""#)
        .replace(r#""asks""#, r#""title":"Button","asks""#);

    assert_eq!(work_in(&answer).id.text(), W);
}

#[test]
fn the_longest_and_the_shortest_hold() {
    for held in [u64::MAX, 0] {
        let answer = ANSWER_WITH_W.replace("300", &held.to_string());

        assert_eq!(work_in(&answer).held_for_seconds, held);
    }
}

#[test]
fn another_status() {
    for status in [201, 401, 404, 500] {
        let refusal = refusal_of(Reply::of(status, ANSWER_WITH_W));

        assert!(matches!(refusal, Failure::AnotherStatus(other) if other.as_u16() == status));
        assert!(refusal.to_string().contains(&status.to_string()));
    }
}

#[test]
fn a_body_that_is_no_answer() {
    for body in ["", "no JSON", r#"{"work":null"#] {
        let refusal = refusal_of(Reply::of(200, body));

        assert!(matches!(refusal, Failure::NoJson(_)), "{body}: {refusal}");
    }
    for body in [
        "{}",
        "null",
        "[null]",
        r#"{"work":[]}"#,
        r#"{"work":"none"}"#,
        r#"{"work":["0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11","session",300,"Move"]}"#,
    ] {
        let refusal = refusal_of(Reply::of(200, body));

        assert!(
            matches!(refusal, Failure::AnotherForm(_)),
            "{body}: {refusal}"
        );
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

        let refusal = refusal_of(Reply::of(200, &answer));

        assert!(
            matches!(refusal, Failure::AnotherForm(_) | Failure::AnotherValue(_)),
            "{answer}: {refusal}"
        );
    }
}

#[test]
fn a_body_that_is_too_large() {
    assert_eq!(work_in(&answer_with_w_of(LARGEST_ANSWER)).id.text(), W);

    let refusal = refusal_of(Reply::of(200, &answer_with_w_of(LARGEST_ANSWER + 1)));

    assert!(matches!(refusal, Failure::TooLarge), "{refusal}");
}

#[test]
fn a_refusal_repeats_neither_the_key_nor_what_the_server_wrote() {
    for body in [
        KEY.to_owned(),
        format!(r#"{{"work":"{KEY}"}}"#),
        ANSWER_WITH_W.replace(W, KEY),
        ANSWER_WITH_W.replace(r#""session""#, &format!("\"{KEY}\"")),
    ] {
        assert!(!refusal_of(Reply::of(200, &body)).to_string().contains(KEY));
    }
}
