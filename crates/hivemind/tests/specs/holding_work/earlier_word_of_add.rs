#![cfg(test)]

use crate::server::Reply;
use crate::session_on_the_record::{NAME, OPEN, SessionOnTheRecord, refused_with};

const EARLIER: &str = "open";
const NAMED_AS_ADD: &str = "hivemind work add";
const NAMED_AS_BEFORE: &str = "hivemind work open";
const GIVEN: [&str; 9] = [
    "--what",
    "Oil the lift",
    "--request",
    "It squeaks, oil it",
    "--part",
    "Buy oil",
    "--part",
    "Oil it",
    "--organization=Acme",
];
const HELD_AS_GIVEN: &str = r#","request":"It squeaks, oil it","parts":[{"text":"Buy oil","done":false},{"text":"Oil it","done":false}]"#;

#[derive(Debug, PartialEq, Eq)]
struct Told {
    status: Option<i32>,
    output: String,
    errors: String,
}

fn told_after(session: &SessionOnTheRecord, words: &[&str]) -> Told {
    let ran = session.runs(words);
    let told = Told {
        status: ran.status,
        errors: ran.errors(),
        output: ran.output,
    };
    assert!(!told.output.contains(NAMED_AS_BEFORE), "{told:?}");
    assert!(!told.errors.contains(NAMED_AS_BEFORE), "{told:?}");
    told
}

fn told_and_sent(word: &str, reply: Reply) -> (Told, Vec<String>) {
    let session = SessionOnTheRecord::with(vec![reply]);
    let told = told_after(&session, &[&[word, NAME], &GIVEN[..]].concat());
    (told, session.said())
}

#[test]
fn the_same_words_behind_each_of_the_two() {
    let replies: [fn() -> Reply; 4] = [
        || OPEN.done_with(HELD_AS_GIVEN),
        || OPEN.done(),
        || refused_with("exists", ""),
        Reply::closed,
    ];

    let added = replies.map(|reply| told_and_sent(OPEN.word, reply()));
    let opened = replies.map(|reply| told_and_sent(EARLIER, reply()));

    assert_eq!(opened, added);
    for (_, sent) in &added {
        assert_eq!(sent.len(), 1, "{sent:?}");
        assert!(
            sent[0].contains(r#""parts":["Buy oil","Oil it"]"#),
            "{sent:?}"
        );
    }
    let [_, _, _, (unanswered, _)] = added;
    assert!(
        unanswered
            .errors
            .contains(&format!("{NAMED_AS_ADD} {NAME}")),
        "{unanswered:?}"
    );
}

#[test]
fn words_behind_open_that_cannot_be_read() {
    let session = SessionOnTheRecord::with(Vec::new());
    for behind in [
        &[][..],
        &[NAME],
        &[NAME, "--what", "s3cret", "--color", "s3cret"],
    ] {
        let opened = told_after(&session, &[&[EARLIER], behind].concat());
        let added = told_after(&session, &[&[OPEN.word], behind].concat());

        assert_eq!(opened, added);
        assert_eq!(opened.status, Some(2), "{opened:?}");
        assert_eq!(opened.output, "", "{opened:?}");
        assert!(
            opened
                .errors
                .contains(&format!("{NAMED_AS_ADD} <name> --what <text>")),
            "{opened:?}"
        );
        assert!(!opened.errors.contains("s3cret"), "{opened:?}");
    }
    assert_eq!(session.seen().connections, 0);
}

#[test]
fn the_help() {
    let session = SessionOnTheRecord::with(Vec::new());
    let first_words = |help: &str| {
        help.lines()
            .filter_map(|line| line.split_whitespace().next())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };

    let listed = told_after(&session, &["--help"]);
    let of_add = told_after(&session, &[OPEN.word, "--help"]);
    let of_open = told_after(&session, &[EARLIER, "--help"]);

    assert_eq!(listed.status, Some(0), "{listed:?}");
    let commands = first_words(&listed.output);
    assert!(commands.iter().any(|word| word == OPEN.word), "{listed:?}");
    assert!(!commands.iter().any(|word| word == EARLIER), "{listed:?}");
    assert_eq!(of_add.status, Some(0), "{of_add:?}");
    assert!(of_add.output.contains(NAMED_AS_ADD), "{of_add:?}");
    assert_eq!(of_open, of_add);
}
