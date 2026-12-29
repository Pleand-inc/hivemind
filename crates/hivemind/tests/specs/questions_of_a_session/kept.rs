#![cfg(test)]

use std::fs;
use std::path::Path;

use hivemind::event_of_a_hook::Event;
use hivemind::kept_questions::{State, ToldEnd};

use crate::computer::PROGRAM;
use crate::hook_of_claude_code::hook_command_of;
use crate::processes::{variables_of, wait_until};
use crate::runs::{ran_with, sessions_listed_on};
use crate::server::Reply;
use crate::session_at_a_question::{
    DENIES, INPUT, SessionAtAQuestion, assert_ended_with, assert_that_it_waits_and_printed_nothing,
    event, event_of_a_call, event_with,
};
use crate::work::{W, id_of};

fn texts_of_the_files_in(folder: &Path) -> Vec<String> {
    let mut texts = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            texts.extend(texts_of_the_files_in(&path));
        } else {
            texts.push(String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned());
        }
    }
    texts
}

#[test]
fn an_input_with_a_password() {
    for (name, result) in [
        ("PostToolUse", r#""tool_response":{"stdout":"s3cret-out"}"#),
        ("PostToolUseFailure", r#""error":"s3cret-out""#),
    ] {
        let away = Reply::with_retry_after("3", 500, "");
        let waiting = SessionAtAQuestion::answered_with(vec![away]);
        let computer = &waiting.session.computer;
        let asked = event_with("Bash", r#"{"command":"login s3cret-in"}"#);
        let hook = waiting.asks_for(&asked);
        let while_the_server_fails = waiting.next_telling();
        assert!(while_the_server_fails.contains("s3cret-in"));

        let mut seen = texts_of_the_files_in(&computer.folder());
        waiting.first_request_for_an_answer();
        seen.extend(texts_of_the_files_in(&computer.folder()));
        seen.extend(variables_of(&hook.process().to_string()));
        let commands = [
            sessions_listed_on(computer),
            ran_with(&mut hook_command_of(Path::new(PROGRAM), computer, "show")),
            waiting.session.takes_work(),
            waiting.call_ran(&event_of_a_call(name, &asked).replacen(
                '{',
                &format!("{{{result},"),
                1,
            )),
        ];
        seen.extend(commands.map(|ran| ran.output.clone() + &ran.errors()));
        seen.extend(texts_of_the_files_in(&computer.folder()));
        seen.extend(texts_of_the_files_in(waiting.temporary.path()));

        assert!(seen.iter().any(|text| text.contains("PATH=")), "{seen:#?}");
        assert!(seen.iter().any(|text| text.contains(r#""digest""#)));
        for text in seen {
            assert!(!text.contains("s3cret"), "{name}: {text}");
        }
        drop(waiting);
        assert_ended_with("", &hook.ended());
    }
}

#[test]
fn what_the_files_hold() {
    let waiting = SessionAtAQuestion::new();
    let _watcher = waiting.session.is_watched();
    let first = waiting.asks();
    let denied = waiting.told_question();
    waiting.session.server.web_says(r#""deny""#, &denied);
    assert_ended_with(DENIES, &first.ended());
    let second = waiting.asks_for(&event_with("Bash", r#"{"command":"uname -m"}"#));
    let open = waiting.told_question();
    let kept_of = |question: &String| waiting.questions().read(&id_of(question)).unwrap();
    wait_until("the end in the file", || kept_of(&denied).told.is_some());

    let [kept_first, kept_second] = [&denied, &open].map(kept_of);

    assert_eq!(kept_first.state, State::Denied);
    assert_eq!(kept_first.told, Some(ToldEnd::Deny));
    assert_eq!(kept_second.state, State::Open);
    assert_eq!(kept_second.told, None);
    assert_ne!(kept_first.digest, kept_second.digest);
    for text in texts_of_the_files_in(&waiting.session.computer.folder().join("questions")) {
        assert!(!text.contains("Bash") && !text.contains("uname"), "{text}");
    }
    assert_that_it_waits_and_printed_nothing(second);
}

#[test]
fn a_hook_holds_its_lock_before_the_file_of_its_question_is_there() {
    let waiting = SessionAtAQuestion::new();
    let files = waiting.session.computer.own().folder("questions").folder(W);
    let locks_of_hooks = || {
        let mut names = files.names().unwrap();
        names.retain(|name| name != "files.lock");
        names
    };
    let no_file_can_be_written = waiting.questions().lock_for_a_change().unwrap();

    let hook = waiting.asks();

    wait_until(
        "the lock of the hook",
        || matches!(&locks_of_hooks()[..], [lock] if files.holds_a_lock(lock.to_str().unwrap()).unwrap()),
    );
    let lock = locks_of_hooks().pop().unwrap();
    assert_eq!(
        waiting.session.server.arrivals_since_the_last_look(),
        [""; 0]
    );
    drop(no_file_can_be_written);
    let question = waiting.told_question();
    assert_eq!(lock.to_str().unwrap(), format!("{question}.lock"));
    let kept = waiting.questions().read(&id_of(&question)).unwrap();
    assert_eq!(kept.state, State::Open);
    assert!(files.holds_a_lock(lock.to_str().unwrap()).unwrap());
    assert_that_it_waits_and_printed_nothing(hook);
    assert!(!files.holds_a_lock(lock.to_str().unwrap()).unwrap());
}

#[test]
fn equal_questions_have_the_same_digest_and_others_another() {
    let digest = |text: &str| Event::read_from(text.as_bytes()).unwrap().digest().unwrap();
    let asked = event();
    let keys_in_another_order = event_with(
        "Bash",
        r#"{ "description":"Print the kernel name", "command":"\u0075name -s" }"#,
    );
    assert_eq!(digest(&asked), digest(&keys_in_another_order));
    assert_eq!(
        digest(&asked),
        digest(&event_of_a_call("PostToolUse", &asked))
    );
    for other in [
        event_with("Read", INPUT),
        event_with("Bash", r#"{"command":"uname -s"}"#),
        asked.replace("1f08d2b0", "1f08d2b1"),
        asked.replace("prompt_id", "prompt"),
    ] {
        assert_ne!(digest(&asked), digest(&other), "{other}");
    }
    for tool in ["AskUserQuestion", "ExitPlanMode"] {
        assert_eq!(
            digest(&event_with(tool, "{}")),
            digest(&event_with(tool, r#"{"answers":{}}"#)),
            "{tool}"
        );
    }
}
