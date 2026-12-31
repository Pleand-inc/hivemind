#![cfg(test)]

use std::fs;
use std::path::Path;
use std::time::Duration;

use hivemind::agent::text_of_the_start;
use tempfile::TempDir;

use super::{assert_refused_for, errors_of_a_run_refused_with};
use crate::agent::{TestAgent, copy_a_program};
use crate::companions::{Accompanied, companion_on};
use crate::computer::{Computer, PROGRAM};
use crate::quick_watcher::{said_in, seconds};
use crate::runs::{computer_with, ran_on, ran_with, run_on};
use crate::server::{Reply, TestServer};
use crate::server_of_checks::O;
use crate::session::Session;
use crate::session_on_the_record::S;
use crate::signs_of_a_session::{IDLE, ListedSession, sign_of};
use crate::work::{KEY, W, w};

const IS_THE_PROGRAM_OF_THE_LIST_TOO: &str = r#"
case "$1" in
  list | agents)
    printf '%s\n' "$@" | tell arguments
    exec "$here/list"
    ;;
esac"#;

#[test]
fn every_key() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after(&format!(
        "{IS_THE_PROGRAM_OF_THE_LIST_TOO}\n{}",
        r#"printf '%s' "$1" | tell first; pwd -P | tell folder"#
    ));
    let projects = TempDir::new().unwrap();
    let text = format!(
        r#"{{"server":"{}/hivemind","folder":{:?},"take":true,"concurrent":100,"load":1000,"answers":true,"remind":false,"signs":false,"agent":[{:?},"--in"],"sessions":[{:?},"list","a $HOME b"],"stop":[{:?},"end"]}}"#,
        server.address(),
        projects.path(),
        agent.program(),
        agent.program(),
        agent.program()
    );
    let computer = computer_with(&text);

    assert_eq!(ran_on(&computer).status, Some(0));

    let requests = server.seen().requests;
    assert_eq!(requests.len(), 2);
    assert!(requests[0].line.starts_with("POST /hivemind/holds "));
    assert_eq!(agent.told("first"), "--in");
    assert_eq!(agent.told("arguments"), "list\na $HOME b\n");
    assert_eq!(
        Path::new(agent.told("folder").trim_end()),
        fs::canonicalize(projects.path()).unwrap()
    );
    assert_eq!(fs::read_to_string(computer.settings_file()).unwrap(), text);
}

#[test]
fn no_agent_is_named() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session_after(&format!(
        "{IS_THE_PROGRAM_OF_THE_LIST_TOO}\n{}",
        r#"printf '%s\n' "$#" "$1" "$3" "$4" | tell start"#
    ));
    agent.program_renamed_to("claude");
    let computer = computer_with(&format!(
        r#"{{"server":"{}","folder":"/","take":true}}"#,
        server.address()
    ));

    let ran = ran_with(run_on(&computer).env("PATH", agent.path_that_finds_it()));

    assert_eq!(ran.status, Some(0));
    let text = text_of_the_start(Path::new(PROGRAM), &w());
    assert_eq!(
        agent.told("start"),
        format!("4\n--settings\n--bg\n{}\n", text.to_str().unwrap())
    );
    assert_eq!(agent.told("arguments"), "agents\n--json\n");
}

#[test]
fn the_server_and_the_folder_alone() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    computer.holds_a_session_of(W, session.agent.leaves_a_session());
    let _watched = computer.holds_the_lock_of_the_watcher_of(W);
    session.server.gets(Reply::with_another_work());
    let settings = format!(
        r#"{{"server":"{}","folder":{:?}}}"#,
        session.server.address(),
        session.agent.folder()
    );
    fs::write(computer.settings_file(), settings).unwrap();

    let _open = Accompanied::quickly_on(computer);

    computer.waits_for_the_end_of_the_round();
    let met = computer.text_of_the_last_round();
    assert!(met.contains("takes no work until"), "{met}");
    computer.replace_in_the_settings(r#""folder""#, r#""take":true,"folder""#);
    computer.waits_for_a_further_round();
    let met = computer.text_of_the_last_round();
    assert!(met.contains("is 1 and"), "{met}");
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
}

#[test]
fn nothing_is_said_of_the_taking() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    session.server.gets(Reply::with_w());
    let settings = format!(
        r#"{{"server":"{}","folder":"/"}}"#,
        session.server.address()
    );
    fs::write(computer.settings_file(), settings).unwrap();
    let mut open = Accompanied::on(computer);

    let arrivals = session.server.arrivals_within(Duration::from_secs(45));

    assert_eq!(said_in(&arrivals), [""; 0]);
    assert!(open.has_its_companion());
}

#[test]
fn a_key_that_does_not_exist() {
    let errors = errors_of_a_run_refused_with(|server| {
        format!(r#"{{"server":"{server}","folder":"/","take":true,"takes":true}}"#)
    });

    for key in [
        "takes",
        "server",
        "folder",
        "take",
        "concurrent",
        "load",
        "answers",
        "remind",
        "signs",
        "checks",
        "agent",
        "sessions",
    ] {
        assert!(errors.contains(&format!("\"{key}\"")), "{key}: {errors}");
    }
}

fn assert_that_the_key_cannot_have(key: &str, value: &str) {
    let errors = errors_of_a_run_refused_with(|server| {
        format!(r#"{{"server":"{server}","folder":"/","take":true,"{key}":{value}}}"#)
    });

    assert!(
        errors.contains(&format!("the value of \"{key}\" cannot be used")),
        "{value}: {errors}"
    );
}

#[test]
fn a_number_of_another_form() {
    for number in ["0", "101", "-1", "1.5", r#""2""#] {
        assert_that_the_key_cannot_have("concurrent", number);
    }
}

#[test]
fn a_load_of_another_form() {
    for load in ["0", "1001", "-1", "1.5", r#""2""#, "null"] {
        assert_that_the_key_cannot_have("load", load);
    }
}

#[test]
fn answers_of_another_form() {
    for answers in [r#""true""#, "1", "null"] {
        assert_that_the_key_cannot_have("answers", answers);
    }
}

#[test]
fn a_reminder_of_another_form() {
    for remind in [r#""false""#, "0", "null"] {
        assert_that_the_key_cannot_have("remind", remind);
    }
}

#[test]
fn nothing_is_said_of_the_signs() {
    let ListedSession { session, open } = ListedSession::new();
    let agent = &session.agent;
    copy_a_program(&agent.program_of_the_list(), &agent.folder().join("claude"));
    let settings = format!(
        r#"{{"server":"{}","folder":"/"}}"#,
        session.server.address()
    );
    fs::write(session.computer.settings_file(), settings).unwrap();
    let mut companion = companion_on(&session.computer, &open.process);
    companion.env("PATH", agent.path_that_finds_it());

    let _open = open.accompanied_by(&mut companion);

    assert_eq!(session.server.next_arrival(), sign_of(S, IDLE));
}

#[test]
fn signs_of_another_form() {
    for signs in [r#""false""#, "0", "null"] {
        assert_that_the_key_cannot_have("signs", signs);

        let listed = ListedSession::new();
        listed
            .session
            .computer
            .replace_in_the_settings(r#""signs":true"#, &format!(r#""signs":{signs}"#));
        let mut of_a_person = listed.gets_a_quick_companion();
        let arrivals = of_a_person.session.server.arrivals_within(seconds(25));

        assert_eq!(said_in(&arrivals), [""; 0], "{signs}");
        assert!(of_a_person.open.has_its_companion(), "{signs}");
    }
}

#[test]
fn checks_of_another_form() {
    let entry = |organization: &str, repository: &str, further: &str| {
        format!(
            r#"{{"organization":"{organization}","repository":"{repository}","folder":"/engine"{further}}}"#
        )
    };
    let whole = entry(O, "engine", "");
    let without = |key: &str| {
        let other = whole.replace(key, "");
        assert_ne!(other, whole, "{key}");
        format!("[{other}]")
    };
    let each_of_its_own: Vec<_> = (0..101)
        .map(|number| entry(O, &format!("engine-{number}"), ""))
        .collect();
    for checks in [
        "{}".to_owned(),
        "null".to_owned(),
        format!("[{}]", each_of_its_own.join(",")),
        without(&format!(r#""organization":"{O}","#)),
        without(r#""repository":"engine","#),
        without(r#","folder":"/engine""#),
        format!("[{}]", entry("dd", "engine", "")),
        format!("[{}]", entry(&O.to_uppercase(), "engine", "")),
        format!("[{}]", entry(O, "a/b", "")),
        format!("[{}]", entry(O, "", "")),
        format!("[{}]", entry(O, &"a".repeat(101), "")),
        format!("[{}]", whole.replace("/engine", "engine")),
        format!("[{}]", entry(O, "engine", r#","reads":"/opt""#)),
        format!("[{}]", entry(O, "engine", r#","reads":["store"]"#)),
        format!("[{}]", entry(O, "engine", r#","writes":["/opt"]"#)),
        format!("[{whole},{whole}]"),
    ] {
        assert_that_the_key_cannot_have("checks", &checks);
    }
}

#[test]
fn a_key_that_is_missing() {
    assert_refused_for("server", |_| r#"{"folder":"/","take":true}"#.to_owned());
    assert_refused_for("folder", |server| {
        format!(r#"{{"server":"{server}","take":true}}"#)
    });
}

#[test]
fn a_value_of_another_form() {
    for (key, value) in [
        ("take", r#""true""#),
        ("take", "null"),
        ("agent", "[]"),
        ("agent", r#""claude""#),
        ("agent", r#"["claude",1]"#),
        ("sessions", "[]"),
        ("sessions", r#""claude agents --json""#),
        ("stop", "[]"),
        ("stop", r#""claude stop""#),
    ] {
        assert_refused_for(key, |server| {
            let taking = if key == "take" { "" } else { r#""take":true,"# };
            format!(r#"{{"server":"{server}","folder":"/",{taking}"{key}":{value}}}"#)
        });
    }
    assert_refused_for("folder", |server| {
        format!(r#"{{"server":"{server}","folder":"projects","take":true}}"#)
    });
    assert_refused_for("server", |_| {
        r#"{"server":1,"folder":"/","take":true}"#.to_owned()
    });
}

#[test]
fn a_file_that_is_no_object() {
    for text in ["", "[]", r#"{"server":"https://work.example""#] {
        let errors = errors_of_a_run_refused_with(|_| text.to_owned());

        assert!(errors.contains("no object in JSON"), "{text}: {errors}");
    }
}

#[test]
fn a_file_that_is_a_text_alone_is_told_without_that_text() {
    let errors = errors_of_a_run_refused_with(|_| format!("{KEY:?}"));

    assert!(errors.contains("see line 1, column "), "{errors}");
    assert!(!errors.contains(KEY), "{errors}");
}

#[test]
fn a_file_that_is_missing_is_named() {
    let computer = Computer::new();

    assert!(
        computer
            .refusal_of_the_settings()
            .contains(computer.settings_file().to_str().unwrap())
    );
}
