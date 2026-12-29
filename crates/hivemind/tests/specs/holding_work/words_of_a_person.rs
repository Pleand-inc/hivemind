#![cfg(test)]

use std::fs;
use std::process::Command;

use crate::computer::{Computer, give};
use crate::conversation::{
    ASKED, NOT_FOUND, WORDS, assert_sends, claim_for, claim_that_was_sent_with, conversation_of,
    keep, session_that_was_told, typed,
};
use crate::session_on_the_record::{
    CLAIM, NAME, S, SessionOnTheRecord, assert_done, assert_holds_each, line_of_a_failure,
};

const BESIDE_THE_WORDS: &str = "from the other one";

#[test]
fn words_that_a_person_wrote() {
    const PASSWORD: &str = "s3cret";
    let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
    let conversation = conversation_of(&session.computer);
    keep(
        &conversation,
        &[typed(&format!("{ASKED}, the password is {PASSWORD}"))],
    );
    let before = fs::read(&conversation).unwrap();

    let ran = session.runs(claim_for(WORDS));

    assert_done(&ran);
    assert_eq!(fs::read(&conversation).unwrap(), before);
    let seen = session.seen();
    let whole = format!("{:?} {} {}", seen.requests, ran.output, ran.errors());
    for beside in [PASSWORD, BESIDE_THE_WORDS] {
        assert!(!whole.contains(beside), "{beside} is in {whole}");
    }
    assert_eq!(seen.said(), [claim_that_was_sent_with(WORDS)]);
}

#[test]
fn words_that_nobody_wrote() {
    for words in [
        "take over move-the-button now",
        " ",
        "take over oil-the-lift",
    ] {
        let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
        let finds_nothing = || {
            let line = line_of_a_failure(&session.runs(claim_for(words)));

            assert_holds_each(
                &line,
                &[
                    "Nothing was sent",
                    NOT_FOUND,
                    "Give them as the person wrote them",
                    &format!("A person can ask in this session to take over {NAME}, by that name"),
                ],
            );
            for not_told in ["now", "oil-the-lift", BESIDE_THE_WORDS] {
                assert!(!line.contains(not_told), "{not_told} is in {line}");
            }
        };

        finds_nothing();
        assert_done(&session.runs(CLAIM.words()));
        finds_nothing();

        assert_eq!(
            session.said(),
            [format!(r#"POST /works/{NAME}/claim {{"session":"{S}"}}"#)]
        );
    }
}

#[test]
fn words_without_the_name_of_the_work_that_a_person_wrote() {
    assert_sends(session_that_was_told(&[typed(ASKED)]), BESIDE_THE_WORDS);
}

fn asserts_that_a_claim_without_words_goes_on(spoil: impl Fn(&Computer)) {
    let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
    spoil(&session.computer);

    assert_done(&session.runs(CLAIM.words()));

    assert_eq!(
        session.said(),
        [format!(r#"POST /works/{NAME}/claim {{"session":"{S}"}}"#)]
    );
}

#[test]
fn a_claim_without_words() {
    asserts_that_a_claim_without_words_goes_on(|computer| give(&conversation_of(computer), 0o000));
    asserts_that_a_claim_without_words_goes_on(|computer| {
        fs::remove_file(conversation_of(computer)).unwrap();
    });
    asserts_that_a_claim_without_words_goes_on(|computer| {
        let pipe = conversation_of(computer);
        fs::remove_file(&pipe).unwrap();
        assert!(Command::new("mkfifo").arg(pipe).status().unwrap().success());
    });
}
