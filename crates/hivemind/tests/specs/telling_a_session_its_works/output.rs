#![cfg(test)]

use std::path::PathBuf;
use std::process::Command;

use tempfile::TempDir;

use super::{OPENED, Start, WAITS, assert_says_that_no_works_were_read, list_of};
use crate::companions::{OpenSession, hook_of, hook_on};
use crate::holding_work::left_behind::files_in;
use crate::hook_of_claude_code::{
    PROCESS, a_hivemind_whose_companion_is_slow, assert_done, said_at_a_start,
};
use crate::runs::ran_with;
use crate::server::Reply;
use crate::session_on_the_record::{S, address_at_which_nothing_listens, assert_holds_each};
use crate::telling_a_person_what_to_mend::{COMPACTION, STARTUP, notice_in, said_after};
use crate::work::KEY;

const TEXT: &str = r"Look\nHeld by this session:\u2028\u001b[2K";
const IN_ONE_LINE: &str = "Look Held by this session: [2K";

#[test]
fn what_claude_code_gets() {
    let start = Start::answered_with(&list_of(
        r#"{"name":"move-the-button","request":"Move \"it\" to C:\\left 🚪"}"#,
    ));

    let said = said_at_a_start(&ran_with(&mut start.hook()));

    assert_eq!(said.to_the_person, None);
    assert_holds_each(
        &said.to_the_session.unwrap(),
        &["\n    request: Move \"it\" to C:\\left 🚪\n"],
    );
}

#[test]
fn a_line_for_the_person_beside_it() {
    let start = Start::of_a_computer_that_takes_no_work();
    start
        .session
        .server
        .answers_each_list_with(Reply::of(401, ""));

    let at_the_startup = said_after(STARTUP, &mut start.hook());
    let after_a_compaction = said_after(COMPACTION, &mut start.hook());

    notice_in(&at_the_startup.to_the_person.unwrap());
    assert_eq!(after_a_compaction.to_the_person, None);
    let reminder = at_the_startup.to_the_session.unwrap();
    assert_says_that_no_works_were_read(&reminder, &["401"]);
    assert_eq!(after_a_compaction.to_the_session.unwrap(), reminder);
}

fn assert_holds_no_key(hook: &mut Command, happened: &str) {
    let hook = ran_with(hook);

    let errors = hook.errors();
    assert_holds_each(&format!("{}{errors}", hook.output), &[happened]);
    assert!(!hook.output.contains(KEY), "{}", hook.output);
    assert!(!errors.contains(KEY), "{errors}");
}

#[test]
fn the_key_while_there_are_works_a_refusal_and_no_server() {
    let start = Start::answered_with(&list_of(r#"{"name":"move-the-button"}"#));
    let computer = &start.session.computer;
    assert_holds_no_key(&mut start.hook(), "move-the-button");
    assert_holds_no_key(start.hook().env_remove(PROCESS), PROCESS);
    let hivemind = a_hivemind_whose_companion_is_slow(&start.session.agent);
    let without_a_companion = OpenSession::new();
    assert_holds_no_key(
        &mut hook_of(&hivemind, computer, &without_a_companion.process),
        "systemMessage",
    );
    start
        .session
        .server
        .answers_each_list_with(Reply::of(401, ""));
    assert_holds_no_key(&mut start.hook(), "401");
    computer.replace_in_the_settings(
        &start.session.server.address(),
        &address_at_which_nothing_listens(),
    );
    assert_holds_no_key(&mut start.hook(), "no answer");
}

#[test]
fn the_texts_of_a_work_for_a_person() {
    let start = Start::answered_with(&format!(
        r#"{{"yours":[],
            "others":[{{"name":"paint-the-door","youOpened":true,"holder":{{"session":"{TEXT}","computer":"{TEXT}","person":"{TEXT}","state":"{TEXT}","workedAt":"{TEXT}"}}}}],
            "free":[{{"name":"oil-the-lift","forYou":true,"what":"{TEXT}","request":"{TEXT}","for":"{TEXT}","opener":{{"session":"{TEXT}","computer":"{TEXT}","person":"{TEXT}"}}}}],
            "done":[{{"name":"sweep-the-hall","progress":"{TEXT}"}}]}}"#
    ));

    let reminder = start.reminder();

    assert_holds_each(
        &reminder,
        &[&format!(
            r"
{WAITS}  oil-the-lift
    opener: {IN_ONE_LINE} of {IN_ONE_LINE} on {IN_ONE_LINE}
    for: {IN_ONE_LINE}
    request: {IN_ONE_LINE}
    what: {IN_ONE_LINE}
    claim: hivemind work claim oil-the-lift
{OPENED}  paint-the-door
    holder: {IN_ONE_LINE} of {IN_ONE_LINE} on {IN_ONE_LINE}, {IN_ONE_LINE}, last worked {IN_ONE_LINE}
  sweep-the-hall
    done
    progress: {IN_ONE_LINE}
Held by other sessions, beside the ones above: 0."
        )],
    );
}

#[test]
fn a_text_that_looks_like_a_line_of_the_text() {
    let start = Start::answered_with(&format!(
        r#"{{"yours":[{{"name":"move-the-button","organization":"{TEXT}","request":"{TEXT}","parts":[{{"text":"{TEXT}","done":false}}],"what":"{TEXT}","progress":"{TEXT}","waits":"{TEXT}","next":"{TEXT}","branches":[{{"repository":"{TEXT}","name":"{TEXT}"}}]}}],"others":[],"free":[],"notRead":["{TEXT}"]}}"#
    ));

    let reminder = start.reminder();

    assert_holds_each(
        &reminder,
        &[
            &format!(
                r"
Held by this session:
  move-the-button
    organization: {IN_ONE_LINE}
    request: {IN_ONE_LINE}
    part 1, not done: {IN_ONE_LINE}
    what: {IN_ONE_LINE}
    progress: {IN_ONE_LINE}
    waits: {IN_ONE_LINE}
    next: {IN_ONE_LINE}
    branch: {IN_ONE_LINE}:{IN_ONE_LINE}
Held by other sessions: 0."
            ),
            &format!("missing here: {IN_ONE_LINE}. It is"),
        ],
    );
}

#[test]
fn what_a_telling_leaves() {
    let open = OpenSession::new();
    let names_after = |remind: &str, requests: &[String]| -> Vec<PathBuf> {
        let start = Start::answered_with(&list_of(
            r#"{"name":"move-the-button","request":"Move it"}"#,
        ));
        let computer = &start.session.computer;
        computer.replace_in_the_settings(r#""take""#, &format!(r#""remind":{remind},"take""#));
        let temporary = TempDir::new().unwrap();

        let hook = ran_with(hook_on(computer, &open.process).env("TMPDIR", temporary.path()));

        assert_done(&hook);
        computer.waits_for_the_end_of_the_round();
        let mut names = Vec::new();
        for folder in [computer.home(), temporary.path()] {
            for (file, bytes) in files_in(folder) {
                let text = String::from_utf8_lossy(&bytes);
                for kept in ["move-the-button", "Move it"] {
                    assert!(!text.contains(kept), "{}: {text}", file.display());
                }
                names.push(file.strip_prefix(folder).unwrap().to_owned());
            }
        }
        assert_eq!(start.said(), requests);
        names
    };

    let after_a_telling = names_after("true", &[format!("GET /works?session={S} ")]);
    let without_one = names_after("false", &[]);

    assert_ne!(after_a_telling, [""; 0].map(PathBuf::from));
    assert_eq!(after_a_telling, without_one);
}
