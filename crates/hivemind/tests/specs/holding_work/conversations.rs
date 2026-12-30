#![cfg(test)]

use std::fs;
use std::path::Path;

use hivemind::process::Process;

use crate::conversation::{
    ASKED, FOLDER, WORDS, assert_finds_nothing, claim_for, claim_that_was_sent_with,
    conversation_of, in_json, keep, projects_of, typed, typed_with,
};
use crate::runs::ran_with;
use crate::session_on_the_record::{CLAIM, NAME, S, SessionOnTheRecord, assert_done, body_with};
use crate::work::W;

const CONFIG_DIR: &str = "CLAUDE_CONFIG_DIR";

fn assert_sends_after(write: impl Fn(&Path), config: Option<&str>) {
    let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
    let home = session.computer.home();
    fs::remove_dir_all(home.join(".claude")).unwrap();
    write(home);
    let folder = home.join("srv/projects");
    fs::create_dir_all(&folder).unwrap();
    let mut command = session.command(claim_for(WORDS));
    command.current_dir(folder);
    if let Some(config) = config {
        let config = if config.is_empty() {
            config.into()
        } else {
            home.join(config)
        };
        command.env(CONFIG_DIR, config);
    }

    assert_done(&ran_with(&mut command));

    assert_eq!(session.said(), [claim_that_was_sent_with(WORDS)]);
}

#[test]
fn another_folder_and_other_places() {
    let file = format!("{S}.jsonl");
    let in_claude = |folder: &str| format!(".claude/projects/{folder}/{file}");

    assert_sends_after(
        |home| keep(&home.join(in_claude("-srv-other")), &[typed(ASKED)]),
        None,
    );
    assert_sends_after(
        |home| {
            keep(
                &home.join(format!("srv/claude/projects/{FOLDER}/{file}")),
                &[typed(ASKED)],
            );
        },
        Some("srv/claude"),
    );
    assert_sends_after(
        |home| keep(&home.join(in_claude(FOLDER)), &[typed(ASKED)]),
        Some(""),
    );
    for (without_the_words, with_them) in [("-srv-a", "-srv-b"), ("-srv-b", "-srv-a")] {
        assert_sends_after(
            |home| {
                keep(&home.join(in_claude(without_the_words)), &[typed("Go on")]);
                keep(&home.join(in_claude(with_them)), &[typed(ASKED)]);
            },
            None,
        );
    }
}

#[test]
fn a_session_that_hivemind_started() {
    const OF_CLAUDE_CODE: &str = "7c5dcf5d-1c0e-4b7e-8b1a-6f0d2a9c4e55";
    let session = SessionOnTheRecord::with(vec![CLAIM.done_for(NAME, W)]);
    session.computer.holds_a_session_of(
        W,
        Process {
            number: 1,
            began: 1,
            boot: None,
        },
    );
    let in_the_background = |text: &str| typed_with(&in_json(text), r#","sessionKind":"bg""#);
    keep(&conversation_of(&session.computer), &[typed("Go on")]);
    keep(
        &conversation_of(&session.computer).with_file_name(format!("{OF_CLAUDE_CODE}.jsonl")),
        &[in_the_background("Go on"), in_the_background(ASKED)],
    );

    assert_done(&session.runs_in(OF_CLAUDE_CODE, claim_for(WORDS)));

    assert_eq!(
        session.bodies(),
        [body_with(&format!(r#""said":"{WORDS}""#)).replace(S, W)]
    );
}

#[test]
fn the_words_in_another_file() {
    for file in [
        format!("{FOLDER}/7c5dcf5d-1c0e-4b7e-8b1a-6f0d2a9c4e55.jsonl"),
        format!("{FOLDER}/{S}/subagents/agent-1.jsonl"),
        format!("{S}.jsonl"),
    ] {
        let session = SessionOnTheRecord::with(vec![CLAIM.done()]);
        keep(&conversation_of(&session.computer), &[typed("Go on")]);
        keep(&projects_of(&session.computer).join(file), &[typed(ASKED)]);

        assert_finds_nothing(session, WORDS);
    }
}
