#![cfg(test)]

use std::fs;
use std::time::SystemTime;

use hivemind::moment::{millisecond_of, second_in_utc_of};

use super::{
    STARTUP, Spoil, cause_told_by, has_a_file_in_the_place_of_the_records, has_no_id, has_no_key,
    has_no_settings_file, has_settings_with_a_key_that_does_not_exist,
    is_named_by_the_records_of_two_works, no_record_at_the_address_in,
    no_record_kept_at_the_address_in, notice_after, notice_in, said_after,
};
use crate::computer::give;
use crate::requests_to_the_server::redirects::redirect;
use crate::server::Reply;
use crate::session_on_the_record::{VARIABLE_OF_THE_SESSION, assert_holds_each};
use crate::telling_a_session_its_works::Start;
use crate::work::{ANOTHER_WORK, W};

const SETS_THE_KEY_AGAIN: &str =
    "Set the key again: <a command that prints the key> | hivemind key set";
const NO_ID: &str = "CLAUDE_CODE_SESSION_ID holds no id of a session of Claude Code. The newest release of hivemind may know this version of Claude Code.";

fn second_now() -> String {
    second_in_utc_of(millisecond_of(SystemTime::now())).unwrap()
}

#[test]
fn the_key_is_not_taken() {
    let start = Start::refused_with(401);

    let line = said_after(STARTUP, &mut start.hook())
        .to_the_person
        .unwrap();

    let (_, after_the_time) = line.split_once("Z ").unwrap();
    assert_eq!(
        after_the_time,
        "hivemind did not reach the record of works. This session does not know its works, and others do not see what it begins. The server does not take the key of this computer (status 401). Set the one that the server gave it: <a command that prints the key> | hivemind key set"
    );
}

#[test]
fn no_record_at_the_address() {
    let moved = |status| (status, redirect(status, "https://elsewhere.example/works"));
    for (status, reply) in [
        (404, Reply::of(404, "")),
        moved(301),
        moved(307),
        moved(308),
    ] {
        let start = Start::of_a_computer_that_takes_no_work();
        start.is_answered_by(reply);

        assert_eq!(
            cause_told_by(&mut start.hook()),
            no_record_at_the_address_in(&start.settings_file(), status)
        );
    }
}

#[test]
fn a_server_that_keeps_no_record() {
    let start = Start::of_a_computer_that_takes_no_work();
    start.is_answered_by(Reply::of(
        404,
        r#"{"error":{"code":"no-record","message":"This server keeps no works."}}"#,
    ));

    assert_eq!(
        cause_told_by(&mut start.hook()),
        no_record_kept_at_the_address_in(&start.settings_file())
    );
}

#[test]
fn no_settings_file() {
    let start = Start::of_a_computer_that_takes_no_work();
    let mut hook = start.hook();
    has_no_settings_file(&start, &mut hook);

    assert_eq!(
        cause_told_by(&mut hook),
        format!(
            "There is no {}. Write it as the README.md of hivemind says, or take the hook out: hivemind hook remove",
            start.settings_file()
        )
    );
}

#[test]
fn settings_that_cannot_be_used() {
    let start = Start::of_a_computer_that_takes_no_work();
    let settings = start.session.computer.settings_file();
    for (text, at_fault) in [
        (
            r#"{"server":"https://work.example","folder":"/","takes":true}"#,
            r#"holds the key "takes", which hivemind does not know."#,
        ),
        (r#"{"folder":"/"}"#, r#"lacks the key "server"."#),
        (
            r#"{"server":"https://work.example","folder":"/","take":"true"}"#,
            r#"the value of "take" cannot be used."#,
        ),
        (
            r#"{"folder":"/","#,
            "is no object in JSON that can be used: see line 1, column 14.",
        ),
    ] {
        fs::write(&settings, text).unwrap();

        let cause = cause_told_by(&mut start.hook());

        assert_holds_each(&cause, &[&start.settings_file(), at_fault]);
        assert!(cause.ends_with(". Correct that file."), "{cause}");
    }

    give(&settings, 0o000);

    assert_eq!(
        cause_told_by(&mut start.hook()),
        format!(
            "{} could not be read: Permission denied (os error 13). Correct that file.",
            settings.display()
        )
    );
}

#[test]
fn no_key() {
    let start = Start::of_a_computer_that_takes_no_work();
    let file = start.session.computer.key_file();
    let key = file.display();
    fs::write(&file, "").unwrap();
    assert_eq!(
        cause_told_by(&mut start.hook()),
        format!(
            "{key} holds no key. A key is 1 to 4,096 characters of ASCII without a space. {SETS_THE_KEY_AGAIN}"
        )
    );

    give(&file, 0o000);
    assert_eq!(
        cause_told_by(&mut start.hook()),
        format!("{key} could not be read: Permission denied (os error 13). {SETS_THE_KEY_AGAIN}")
    );

    fs::remove_file(&file).unwrap();
    assert_eq!(
        cause_told_by(&mut start.hook()),
        format!(
            "No key is set: there is no {key}. Pipe one in: <a command that prints the key> | hivemind key set"
        )
    );
}

#[test]
fn neither_settings_nor_a_key() {
    let start = Start::of_a_computer_that_takes_no_work();
    let mut hook = start.hook();
    has_no_settings_file(&start, &mut hook);
    has_no_key(&start, &mut hook);

    let said = said_after(STARTUP, &mut hook);

    for text in [said.to_the_person.unwrap(), said.to_the_session.unwrap()] {
        assert_holds_each(&text, &[&start.settings_file()]);
        assert!(!text.contains(&start.key_file()), "{text}");
    }
}

#[test]
fn the_cause_in_the_notice_and_in_the_reminder() {
    let is_answered = |reply: fn() -> Reply| {
        let start = Start::of_a_computer_that_takes_no_work();
        start.is_answered_by(reply());
        let hook = start.hook();
        (start, hook)
    };
    let is_spoiled_by = |spoil: Spoil| {
        let start = Start::of_a_computer_that_takes_no_work();
        let mut hook = start.hook();
        spoil(&start, &mut hook);
        (start, hook)
    };
    let without_a_key = is_spoiled_by(has_no_key);
    let key_file = without_a_key.0.key_file();
    let without_the_folder = is_spoiled_by(has_a_file_in_the_place_of_the_records);
    let folder = without_the_folder
        .0
        .folder_of_the_records()
        .display()
        .to_string();

    for ((_start, mut hook), named) in [
        (
            is_spoiled_by(has_settings_with_a_key_that_does_not_exist),
            vec!["takes"],
        ),
        (without_a_key, vec![key_file.as_str()]),
        (is_answered(|| Reply::of(401, "")), vec!["401"]),
        (is_answered(|| Reply::of(404, "")), vec!["404"]),
        (is_answered(|| Reply::of(307, "")), vec!["307"]),
        (
            is_answered(|| Reply::of(404, r#"{"error":{"code":"no-record"}}"#)),
            vec!["keeps no record of works"],
        ),
        (is_spoiled_by(has_no_id), vec![VARIABLE_OF_THE_SESSION]),
        (
            is_spoiled_by(is_named_by_the_records_of_two_works),
            vec![W, ANOTHER_WORK],
        ),
        (without_the_folder, vec![folder.as_str()]),
    ] {
        let said = said_after(STARTUP, &mut hook);

        assert_holds_each(&notice_in(&said.to_the_person.unwrap()).cause, &named);
        assert_holds_each(&said.to_the_session.unwrap(), &named);
    }
}

#[test]
fn how_each_notice_begins() {
    let has_no_record: Spoil = |start, _| start.is_answered_by(Reply::of(404, ""));
    for spoil in [
        has_no_settings_file,
        has_no_key,
        has_no_record,
        has_no_id,
        is_named_by_the_records_of_two_works,
    ] {
        let start = Start::of_a_computer_that_takes_no_work();
        let mut hook = start.hook();
        spoil(&start, &mut hook);
        let began = second_now();

        let notice = notice_after(STARTUP, &mut hook);

        let time = notice.time;
        assert!((began..=second_now()).contains(&time), "{time}");
    }
}

#[test]
fn a_session_that_is_not_known() {
    let start = Start::of_a_computer_that_takes_no_work();
    let mut hook = start.hook();
    has_no_id(&start, &mut hook);
    assert_eq!(cause_told_by(&mut hook), NO_ID);
    assert_eq!(
        cause_told_by(start.hook().env(VARIABLE_OF_THE_SESSION, "x")),
        NO_ID
    );

    let named_twice = Start::of_a_computer_that_takes_no_work();
    is_named_by_the_records_of_two_works(&named_twice, &mut named_twice.hook());
    assert_eq!(
        cause_told_by(&mut named_twice.hook()),
        format!(
            "The records of two works, {W} and {ANOTHER_WORK}, name the session that CLAUDE_CODE_SESSION_ID gives, so it is not known for which it acts. Begin a new session."
        )
    );

    let folder = start.folder_of_the_records();
    fs::create_dir(&folder).unwrap();
    give(&folder, 0o000);
    let cause = cause_told_by(&mut start.hook());
    give(&folder, 0o700);
    assert_eq!(
        cause,
        format!(
            "Whether hivemind started this session for a work is not known. {} could not be read: Permission denied (os error 13). Make it a folder that you can read.",
            folder.display()
        )
    );
}

#[test]
fn one_line() {
    let start = Start::of_a_computer_that_takes_no_work();
    start.has_in_its_settings(r#""takes\n\u001b[2K":true"#);

    let line = said_after(STARTUP, &mut start.hook())
        .to_the_person
        .unwrap();

    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(!line.contains('\u{1b}'), "{line}");
}

#[test]
fn a_path_with_a_line_feed_in_it() {
    let start = Start::of_a_computer_that_takes_no_work();
    let home = start.session.computer.home().join("two\nlines");
    fs::create_dir(&home).unwrap();

    let cause = cause_told_by(start.hook().env("HOME", home));

    assert_holds_each(&cause, &["/two lines/.hivemind/settings.json"]);
}
