#![cfg(test)]

use std::fs;

use crate::conversation::{
    WORDS, assert_finds_nothing, assert_sends, conversation_of, in_json,
    sent_while_the_session_worked, session_that_was_told, typed, typed_with,
};
use crate::session_on_the_record::{CLAIM, SessionOnTheRecord};

const ASKED: &str = "Please take over move-the-button";

fn text_between_two_others(text: &str) -> String {
    format!(
        r#"[{{"type":"text","text":"Look"}},{{"type":"image","source":{{"data":"aGk="}}}},{{"type":"text","text":{}}}]"#,
        in_json(text)
    )
}

fn lines_of_others_with(text: &str) -> Vec<String> {
    let text = in_json(text);
    let message = format!(r#""message":{{"content":{text}}}"#);
    let of_a_person = r#""origin":{"kind":"human"}"#;
    let from = |beside: &str| format!(r#"{{"type":"user","by":"human",{beside}{message}}}"#);
    let attached = |kind: &str, origin: &str| {
        format!(
            r#"{{"type":"attachment","by":"human","attachment":{{"type":"{kind}","origin":{{"kind":"{origin}"}},"prompt":{text}}}}}"#
        )
    };
    vec![
        format!(r#"{{"type":"assistant",{of_a_person},{message}}}"#),
        from(""),
        from(r#""isMeta":true,"#),
        from(r#""isCompactSummary":true,"#),
        from(r#""origin":{"kind":"peer"},"#),
        from(r#""origin":{"kind":"task-notification"},"#),
        from(r#""origin":{"kind":"Human"},"#),
        from(r#""origin":"human","#),
        from(r#""origin":["human"],"#),
        typed_with(
            &format!(
                r#"[{{"type":"tool_result","text":{text},"content":[{{"type":"text","text":{text}}}]}}]"#
            ),
            "",
        ),
        attached("queued_command", "peer"),
        attached("skill_listing", "human"),
        format!(r#"{{"type":"queue-operation",{of_a_person},{message},"content":{text}}}"#),
        typed_with(&format!(r#"[{{"type":"image","text":{text}}}]"#), ""),
        typed_with(&text, "").trim_end_matches('}').to_owned(),
    ]
}

#[test]
fn a_message_in_each_form() {
    let text = in_json(ASKED);
    let list = text_between_two_others(ASKED);
    for message in [
        typed_with(&text, ""),
        typed_with(&list, ""),
        sent_while_the_session_worked(&text),
        sent_while_the_session_worked(&list),
    ] {
        let mut lines = lines_of_others_with("Take over oil-the-lift");
        lines.push(message);

        assert_sends(session_that_was_told(&lines), WORDS);
    }
}

#[test]
fn what_others_wrote() {
    for line in lines_of_others_with(WORDS) {
        assert_finds_nothing(session_that_was_told(&[line]), WORDS);
    }
}

#[test]
fn lines_that_cannot_be_read_beside_one_that_can() {
    let unread = [
        b"human, but no JSON".to_vec(),
        Vec::new(),
        b"7".to_vec(),
        b"{\"type\":\"user\",\"origin\":{\"kind\":\"human\"},\"message\":{\"content\":\"\xff\"}}"
            .to_vec(),
        typed_with("7", "").into_bytes(),
    ];
    let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
    let lines = [
        unread.to_vec(),
        vec![typed(ASKED).into_bytes()],
        unread.to_vec(),
    ]
    .concat();
    fs::write(conversation_of(&session.computer), lines.join(&b'\n')).unwrap();

    assert_sends(session, WORDS);
}

#[test]
fn fields_that_this_spec_does_not_name() {
    let message = typed_with(
        &in_json(ASKED),
        r#","promptSource":"sdk","version":"9.9.9","future":{"kind":"peer"}"#,
    )
    .replace(r#""kind":"human""#, r#""kind":"human","future":7"#);

    assert_sends(session_that_was_told(&[message]), WORDS);
}

#[test]
fn a_field_of_the_other_form_and_a_part_of_no_form() {
    let of_the_other_form = typed_with(&in_json(ASKED), r#","attachment":7,"sessionKind":7"#);
    let parts = format!(
        r#"[7,{{"type":"text","text":7}},{{"type":"text","text":{}}}]"#,
        in_json(ASKED)
    );

    for message in [of_the_other_form, typed_with(&parts, "")] {
        assert_sends(session_that_was_told(&[message]), WORDS);
    }
}
