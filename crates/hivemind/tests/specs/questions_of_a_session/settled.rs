#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::agent::TestAgent;
use crate::companions::ROOM_OF_A_BUSY_COMPUTER;
use crate::server::Reply;
use crate::session::Session;
use crate::session_at_a_question::{
    SessionAtAQuestion, assert_ended_with, assert_that_they_run_5_seconds_later, event,
    event_of_a_call,
};
use crate::work::{ANOTHER_WORK, W};

const LONGEST_RUN: Duration = Duration::from_secs(2);

type States = BTreeMap<PathBuf, (SystemTime, Vec<u8>)>;

fn states_of_what_stands_in(folder: &Path) -> States {
    let mut states = States::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let changed = fs::metadata(&path).unwrap().modified().unwrap();
        if path.is_dir() {
            states.extend(states_of_what_stands_in(&path));
            states.insert(path, (changed, Vec::new()));
        } else {
            let text = fs::read(&path).unwrap();
            states.insert(path, (changed, text));
        }
    }
    states
}

fn assert_that_it_changes_nothing(waiting: &SessionAtAQuestion, call: &str) {
    let folder = waiting.session.computer.folder();
    let before = states_of_what_stands_in(&folder);
    waiting.session.server.arrivals_since_the_last_look();

    let ran = waiting.call_ran(call);

    assert_ended_with("", &ran);
    assert!(
        ran.lasted < LONGEST_RUN + ROOM_OF_A_BUSY_COMPUTER,
        "{:?}",
        ran.lasted
    );
    assert_eq!(states_of_what_stands_in(&folder), before);
    assert_eq!(
        waiting.session.server.arrivals_since_the_last_look(),
        [""; 0]
    );
}

#[test]
fn a_call_without_a_question() {
    let agent =
        TestAgent::that_starts_a_session_after("echo $$ | tell process\nsleep 20 > /dev/null");
    let waiting = SessionAtAQuestion::of(Session::of_a_server_that_goes_on_after(
        vec![Reply::with_another_work()],
        agent,
    ));
    let mut run = waiting.session.starts_to_take_work();
    waiting.session.agent.told("process");
    let call = event_of_a_call("PostToolUse", &event());

    assert_that_it_changes_nothing(&waiting, &call);

    let hook = waiting.asks();
    waiting.told_question();
    hook.killed();
    let of_another_tool = call.replace(r#""Bash""#, r#""Read""#);
    assert_that_it_changes_nothing(&waiting, &of_another_tool);
    assert!(run.still_runs());
    assert_eq!(run.ended().output, format!("{ANOTHER_WORK}\n"));
}

#[test]
fn an_event_that_cannot_be_read_and_a_work_that_no_run_took() {
    let waiting = SessionAtAQuestion::new();
    let call = event_of_a_call("PostToolUse", &event());

    for (work, text) in [(W, "{"), (ANOTHER_WORK, &call), ("no-identifier", &call)] {
        assert_ended_with("", &waiting.call_ran_in(work, text));
    }
}

#[test]
fn a_call_that_cannot_be_written_down() {
    let waiting = SessionAtAQuestion::new();
    let mut hook = waiting.asks();
    let question = waiting.told_question();
    waiting.cannot_write_the_file_of(&question);

    let ran = waiting.call_ran(&event_of_a_call("PostToolUse", &event()));

    assert_eq!(ran.status, Some(0));
    assert_eq!(ran.output, "");
    assert_that_they_run_5_seconds_later([&mut hook]);
}
