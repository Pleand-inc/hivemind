#![cfg(test)]

use crate::server::Reply;
use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, Counted, EACH_BUT_RELEASE, NAME, NOTE, OPEN, RELEASE_WITH_NEXT, REQUEST,
    S, START, SessionOnTheRecord, TICK, UNTICK, answer_with_the_work, assert_done, counted_after,
    counted_with, refusal, session_in_json,
};

const ANOTHER_SESSION: &str = "0a1b2c3d-ce5c-4a33-83f4-94fa9bf3be6f";
const LARGEST_ANSWER: usize = 1_000_000;

fn assert_neither(reply: Reply, act: Act) {
    let body = String::from_utf8(reply.at_once.clone()).unwrap();
    assert_eq!(counted_after(reply, act), Counted::Neither, "{body}");
}

fn answer_in_which(act: Act, state: &'static str, session: Option<&'static str>) -> Reply {
    let answered = Act {
        state,
        session,
        ..act
    };
    answered.done()
}

fn output_of_a_claim_answered_with(beside: &str) -> String {
    let session = SessionOnTheRecord::with(vec![CLAIM.done_with(beside)]);
    let ran = session.runs(CLAIM.words());
    assert_done(&ran);
    ran.output
}

fn claimed_with_bytes(count: usize) -> Reply {
    let empty = CLAIM.answer_with(r#","color":"""#);
    let color = "a".repeat(count - empty.len());
    let answer = CLAIM.answer_with(&format!(r#","color":"{color}""#));
    assert_eq!(answer.len(), count);
    Reply::of(200, &answer)
}

#[test]
fn an_answer_to_each_command() {
    for act in EACH_BUT_RELEASE {
        assert_eq!(counted_after(act.done(), act), Counted::Done);
    }
}

#[test]
fn values_that_the_record_does_not_hold() {
    let output = output_of_a_claim_answered_with(
        r#","what":null,"progress":null,"waits":"","branches":[{"repository":"engine","name":"feat/a","pullRequest":null},{"repository":"engine","name":"feat/b"}]"#,
    );

    assert_eq!(
        output,
        "Held by this session:\n  move-the-button\n    branch: engine:feat/a\n    branch: engine:feat/b\n"
    );
}

#[test]
fn fields_that_the_spec_does_not_name() {
    let work = CLAIM.work_with(r#","color":"red""#);
    let reply = Reply::of(200, &format!(r#"{{"queue":7,"work":{{{work}}}}}"#));

    assert_eq!(counted_after(reply, CLAIM), Counted::Done);
}

#[test]
fn another_work_another_state_or_another_session() {
    for reply in [
        CLAIM.done_for("move-the-door", S),
        answer_in_which(CLAIM, "open", Some(S)),
        answer_in_which(CLAIM, "done", Some(S)),
        answer_in_which(CLAIM, "held", Some(ANOTHER_SESSION)),
        answer_in_which(CLAIM, "held", None),
    ] {
        assert_neither(reply, CLAIM);
    }
}

#[test]
fn a_session_that_nobody_asked_for() {
    assert_neither(answer_in_which(OPEN, "open", Some(S)), OPEN);
}

#[test]
fn the_state_of_another_command() {
    for (act, state, session) in [
        (START, "open", None),
        (NOTE, "open", None),
        (REQUEST, "open", None),
        (TICK, "open", None),
        (UNTICK, "open", None),
        (COMPLETE, "open", None),
        (RELEASE_WITH_NEXT, "open", None),
        (OPEN, "held", Some(S)),
        (COMPLETE, "held", Some(S)),
    ] {
        assert_neither(answer_in_which(act, state, session), act);
    }
}

#[test]
fn one_wrong_value_at_each_command() {
    for act in EACH_BUT_RELEASE.into_iter().chain([RELEASE_WITH_NEXT]) {
        assert_neither(act.done_for("move-the-door", S), act);
        assert_neither(answer_in_which(act, act.state, Some(ANOTHER_SESSION)), act);
        if act.word != COMPLETE.word {
            assert_neither(answer_in_which(act, "done", act.session), act);
        }
    }
}

#[test]
fn values_that_the_record_holds() {
    let output = output_of_a_claim_answered_with(
        r#","what":"a","progress":"b","waits":"c","next":"d","branches":[{"repository":"engine","name":"feat/a","pullRequest":12}]"#,
    );

    assert_eq!(
        output,
        "Held by this session:\n  move-the-button\n    what: a\n    progress: b\n    waits: c\n    next: d\n    branch: engine:feat/a #12\n"
    );
}

#[test]
fn a_request_and_its_parts() {
    const REQUEST_ALONE: &str = "    request: Move it\n";
    for (beside, lines) in [
        (
            r#","request":"Move it","parts":[{"text":"b","done":true},{"text":"a","done":false,"color":"red"}]"#,
            "    request: Move it\n    part 1, done: b\n    part 2, not done: a\n",
        ),
        (r#","request":"Move it","parts":[]"#, REQUEST_ALONE),
        (r#","request":"Move it""#, REQUEST_ALONE),
        (r#","request":null"#, ""),
        (r#","request":"""#, ""),
        ("", ""),
    ] {
        assert_eq!(
            output_of_a_claim_answered_with(beside),
            format!("Held by this session:\n  move-the-button\n{lines}"),
            "{beside}"
        );
    }
}

#[test]
fn parts_of_another_form() {
    for beside in [
        r#""request":7"#,
        r#""parts":null"#,
        r#""parts":"a""#,
        r#""parts":["a"]"#,
        r#""parts":[{"text":"a"}]"#,
        r#""parts":[{"done":true}]"#,
        r#""parts":[{"text":7,"done":true}]"#,
        r#""parts":[{"text":"a","done":"yes"}]"#,
    ] {
        assert_neither(CLAIM.done_with(&format!(",{beside}")), CLAIM);
    }
}

#[test]
fn the_organization_of_the_request() {
    const ACME: &str = r#","organization":"Acme""#;
    const NONE: &str = r#","organization":null"#;
    for (options, answered) in [
        (&["--organization", "Acme"][..], &[ACME][..]),
        (&["--without-organization"], &[NONE, ""]),
        (&[], &[ACME, NONE, ""]),
    ] {
        for (act, answered) in EACH_BUT_RELEASE
            .iter()
            .flat_map(|act| answered.iter().map(move |answered| (act, answered)))
        {
            assert_eq!(
                counted_with(act.done_with(answered), &act.words_with(options)),
                Counted::Done,
                "{act:?} {options:?} {answered}"
            );
        }
    }
}

#[test]
fn another_organization_than_that_of_the_request() {
    let of_acme = ["--organization", "Acme"];
    for (options, answered) in [
        (&of_acme[..], r#","organization":"Lifts & Sons""#),
        (&of_acme, r#","organization":"acme""#),
        (&of_acme, r#","organization":null"#),
        (&of_acme, ""),
        (&["--without-organization"], r#","organization":"Acme""#),
        (&[], r#","organization":7"#),
    ] {
        assert_eq!(
            counted_with(START.done_with(answered), &START.words_with(options)),
            Counted::Neither,
            "{options:?} {answered}"
        );
    }
}

#[test]
fn another_status() {
    let done = START.answer_with("");
    for status in [201, 204, 302, 400, 401, 404, 500] {
        assert_neither(Reply::of(status, &done), START);
    }
    for status in [200, 401, 403, 413, 500, 503] {
        assert_neither(Reply::of(status, &refusal("exists", "")), START);
    }
}

#[test]
fn a_body_of_another_form() {
    let of_s = session_in_json(Some(S));
    let work_without_a_name = format!(r#""state":"held","session":{of_s}"#);
    let work_without_a_state = format!(r#""name":"{NAME}","session":{of_s}"#);
    let work_without_a_session = format!(r#""name":"{NAME}","state":"held""#);
    for body in [
        "",
        "held",
        r#"{"works":[]}"#,
        &answer_with_the_work(&work_without_a_name),
        &answer_with_the_work(&work_without_a_state),
        &answer_with_the_work(&work_without_a_session),
        &CLAIM.answer_with(r#","what":7"#),
        &CLAIM.answer_with(r#","progress":7"#),
        &CLAIM.answer_with(r#","waits":7"#),
        &CLAIM.answer_with(r#","next":7"#),
        &CLAIM.answer_with(r#","branches":[{"repository":"engine"}]"#),
    ] {
        assert_neither(Reply::of(200, body), CLAIM);
    }
    for status in [400, 404, 409] {
        for body in [
            "",
            "<html>",
            r#"{"refused":"held"}"#,
            r#"{"error":"held"}"#,
            r#"{"error":{"message":"Another session holds the work."}}"#,
            &refusal("", ""),
            &refusal("Held", ""),
            &refusal("held now", ""),
            &refusal(&"a".repeat(51), ""),
        ] {
            assert_neither(Reply::of(status, body), CLAIM);
        }
    }
}

#[test]
fn a_body_that_is_too_large() {
    assert_eq!(
        counted_after(claimed_with_bytes(LARGEST_ANSWER), CLAIM),
        Counted::Done
    );
    assert_eq!(
        counted_after(claimed_with_bytes(LARGEST_ANSWER + 1), CLAIM),
        Counted::Neither
    );
}
