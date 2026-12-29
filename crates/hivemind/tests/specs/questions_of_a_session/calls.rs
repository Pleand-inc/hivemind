#![cfg(test)]

use std::thread;
use std::time::Duration;

use crate::quick_watcher::seconds;
use crate::server::told_the_end_of_the_question;
use crate::session_at_a_question::{
    INPUT, SessionAtAQuestion, answered_after, assert_ended_with,
    assert_that_it_ends_soon_without_a_decision, assert_that_they_run_5_seconds_later, event,
    event_of_a_call, event_with,
};
use crate::work::{ANOTHER_WORK, W};

fn assert_that_the_call_ends_the_question(call: &str, asked: &str) {
    let waiting = SessionAtAQuestion::new();
    let hook = waiting.asks_for(asked);
    waiting.told_question();

    assert_ended_with("", &waiting.call_ran(call));

    assert_that_it_ends_soon_without_a_decision(hook);
}

#[test]
fn a_yes_at_the_terminal() {
    for name in ["PostToolUse", "PostToolUseFailure"] {
        let waiting = SessionAtAQuestion::new();
        let _watcher = waiting.session.is_watched();
        let hook = waiting.asks();
        let question = waiting.told_question();

        assert_ended_with("", &waiting.call_ran(&event_of_a_call(name, &event())));

        assert_that_it_ends_soon_without_a_decision(hook);
        waiting.end_arrives_soon(&question, "null");
    }
}

#[test]
fn an_answer_that_comes_too_late() {
    thread::scope(|scope| {
        for pause in [2, 6].map(Duration::from_secs) {
            scope.spawn(move || {
                let held_back = answered_after(pause, "deny");
                let waiting = SessionAtAQuestion::whose_question_was_taken_before(vec![held_back]);
                let _watcher = waiting.session.is_watched();
                let hook = waiting.asks();
                let question = waiting.first_request_for_an_answer();

                waiting.equal_call_ran("toolu_01");

                assert_that_it_ends_soon_without_a_decision(hook);
                let ends = waiting.ends_within(pause + seconds(75));
                assert_eq!(ends, [told_the_end_of_the_question(&question, "null")]);
            });
        }
    });
}

#[test]
fn other_calls() {
    let call = event_of_a_call("PostToolUse", &event());
    thread::scope(|scope| {
        for (another, work) in [
            (call.replace("1f08d2b0", "1f08d2b1"), W),
            (call.replace(r#""Bash""#, r#""Read""#), W),
            (call.replace("uname -s", "uname -m"), W),
            (call.replace("prompt_id", "prompt"), W),
            (call.clone(), ANOTHER_WORK),
        ] {
            scope.spawn(move || {
                let waiting = SessionAtAQuestion::new();
                let mut hook = waiting.asks();
                waiting.told_question();

                assert_ended_with("", &waiting.call_ran_in(work, &another));

                assert_that_they_run_5_seconds_later([&mut hook]);
            });
        }
    });
}

#[test]
fn keys_in_another_order() {
    let another_order = event().replace(
        INPUT,
        r#"{"description":"Print the kernel name","command":"uname -s"}"#,
    );

    assert_that_the_call_ends_the_question(
        &event_of_a_call("PostToolUse", &another_order),
        &event(),
    );
}

#[test]
fn a_session_that_claude_code_started_anew() {
    let without_a_prompt = event().replace("prompt_id", "prompt");

    assert_that_the_call_ends_the_question(
        &event_of_a_call("PostToolUse", &without_a_prompt),
        &without_a_prompt,
    );
}

#[test]
fn a_choice() {
    for (tool, asked, ran) in [
        (
            "AskUserQuestion",
            r#"{"questions":["Which?"]}"#,
            r#"{"questions":["Which?"],"answers":{"Which?":"This"},"annotations":{}}"#,
        ),
        (
            "ExitPlanMode",
            r#"{"plan":"Move it"}"#,
            r#"{"plan":"Leave it"}"#,
        ),
    ] {
        assert_that_the_call_ends_the_question(
            &event_of_a_call("PostToolUse", &event_with(tool, ran)),
            &event_with(tool, asked),
        );
    }
}

#[test]
fn a_call_without_an_identifier_of_its_own() {
    let without_it = event().replace("PermissionRequest", "PostToolUse");

    assert_that_the_call_ends_the_question(&without_it, &event());
}
