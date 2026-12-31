#![cfg(test)]

use crate::server::Reply;
use crate::session_on_the_record::{
    Act, CLAIM, COMPLETE, NOTE, OPEN_FOR_A_PERSON, START, SessionOnTheRecord, answer_with_the_work,
    assert_done, assert_holds_each, line_of_a_refusal, listed, refused_with,
};

const LOOKS_LIKE_THE_OUTPUT: &str =
    r"Look\nHeld by this session:\r\n  paint-the-door\u2028\u001b[2K\u009b";
const IN_ONE_LINE: &str = "Look Held by this session:   paint-the-door [2K";

fn values() -> String {
    let texts = [
        "organization",
        "request",
        "what",
        "progress",
        "waits",
        "next",
    ]
    .map(|field| format!(r#""{field}":"{LOOKS_LIKE_THE_OUTPUT}""#))
    .join(",");
    format!(
        r#"{texts},"parts":[{{"text":"{LOOKS_LIKE_THE_OUTPUT}","done":true}}],"branches":[{{"repository":"{LOOKS_LIKE_THE_OUTPUT}","name":"{LOOKS_LIKE_THE_OUTPUT}"}}]"#
    )
}

fn holder() -> String {
    let texts = ["session", "computer", "state", "workedAt"]
        .map(|field| format!(r#""{field}":"{LOOKS_LIKE_THE_OUTPUT}""#))
        .join(",");
    format!(r#""holder":{{{texts}}}"#)
}

fn told_holder() -> String {
    format!("{IN_ONE_LINE} on {IN_ONE_LINE}, {IN_ONE_LINE}, last worked {IN_ONE_LINE}")
}

fn entry(name: &str, holder: &str) -> String {
    format!(
        "  {name}\n    organization: {IN_ONE_LINE}\n{holder}    request: {IN_ONE_LINE}\n    part 1, done: {IN_ONE_LINE}\n    what: {IN_ONE_LINE}\n    progress: {IN_ONE_LINE}\n    waits: {IN_ONE_LINE}\n    next: {IN_ONE_LINE}\n    branch: {IN_ONE_LINE}:{IN_ONE_LINE}\n"
    )
}

fn refusal(act: Act, word: &str, beside: &str) -> String {
    let session = SessionOnTheRecord::with(vec![refused_with(word, beside)]);
    line_of_a_refusal(&session.runs(act.words()))
}

#[test]
fn a_text_that_looks_like_the_output() {
    let list = listed(&format!(
        r#"{{"yours":[],"others":[{{"name":"oil-the-lift",{},{}}}],"free":[]}}"#,
        values(),
        holder()
    ));
    assert_done(&list);
    assert_holds_each(
        &list.output,
        &[&entry(
            "oil-the-lift",
            &format!("    holder: {}\n", told_holder()),
        )],
    );

    let claim = SessionOnTheRecord::with(vec![Reply::of(
        200,
        &answer_with_the_work(&CLAIM.work_with(&format!(",{}", values()))),
    )])
    .runs(CLAIM.words());
    assert_done(&claim);
    assert_eq!(
        claim.output,
        format!("Held by this session:\n{}", entry("move-the-button", ""))
    );

    for (act, word) in [(START, "exists"), (CLAIM, "held"), (NOTE, "not-holder")] {
        let line = refusal(act, word, &format!(",{}", holder()));
        assert_holds_each(&line, &[&told_holder()]);
    }
    assert_holds_each(
        &refusal(
            COMPLETE,
            "held-twice",
            &format!(r#","organizations":["{LOOKS_LIKE_THE_OUTPUT}"]"#),
        ),
        &[&format!("--organization '{IN_ONE_LINE}'")],
    );
    assert_holds_each(
        &refusal(
            NOTE,
            "branch-taken",
            &format!(r#","work":"{LOOKS_LIKE_THE_OUTPUT}""#),
        ),
        &[IN_ONE_LINE],
    );
}

#[test]
fn the_texts_of_a_work_for_a_person() {
    const TEXT: &str = r"Look\nHeld by this session:\u001b";
    const TOLD: &str = "Look Held by this session:";

    let list = listed(&format!(
        r#"{{"yours":[],"others":[],"free":[{{"name":"oil-the-lift","opener":{{"session":"{TEXT}","computer":"{TEXT}","person":"{TEXT}"}},"for":"{TEXT}"}}]}}"#
    ));
    assert_done(&list);
    assert_holds_each(
        &list.output,
        &[&format!(
            "\n  oil-the-lift\n    opener: {TOLD} of {TOLD} on {TOLD}\n    for: {TOLD}\n"
        )],
    );

    let added = SessionOnTheRecord::with(vec![
        OPEN_FOR_A_PERSON.done_with(&format!(r#","for":"{TEXT}""#)),
    ])
    .runs(OPEN_FOR_A_PERSON.words());
    assert_done(&added);
    assert_eq!(
        added.output,
        format!("Held by no session:\n  move-the-button\n    for: {TOLD}\n")
    );

    assert_holds_each(
        &refusal(
            OPEN_FOR_A_PERSON,
            "ambiguous-person",
            &format!(r#","persons":["{TEXT}"]"#),
        ),
        &[&format!("--for '{TOLD}'")],
    );
}

#[test]
fn the_other_line_ends_a_tab_and_other_control_characters() {
    const NEXT: &str = r"a\rb\u0085c\u2029d\t\u0000\u0007\u0008\u000b\u000c\u007f\u0080e";

    let list = listed(&format!(
        r#"{{"yours":[{{"name":"oil-the-lift","next":"{NEXT}"}}],"others":[],"free":[]}}"#
    ));

    assert_done(&list);
    assert_holds_each(&list.output, &["    next: a b c d\te\n"]);
}
