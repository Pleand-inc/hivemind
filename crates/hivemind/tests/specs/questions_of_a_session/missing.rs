#![cfg(test)]

use std::fs;
use std::process::Command;
use std::time::Duration;

use crate::companions::{OpenSession, ROOM_OF_A_BUSY_COMPUTER};
use crate::hook_of_claude_code::PROCESS;
use crate::runs::start_with;
use crate::session_at_a_question::{SessionAtAQuestion, event_with};
use crate::work::{ANOTHER_WORK, W};

const LONGEST_TIME_TO_THE_END: Duration = Duration::from_secs(2);

struct Refusal {
    waiting: SessionAtAQuestion,
    cause: String,
}

impl Refusal {
    fn that_names(cause: impl Into<String>) -> Self {
        Self {
            waiting: SessionAtAQuestion::new(),
            cause: cause.into(),
        }
    }

    fn assert_for(&self, event: &str, command: &mut Command) {
        let ran = start_with(event, command).ended();

        let line = ran.errors();
        assert_eq!(ran.status, Some(1), "{line}");
        assert_eq!(ran.output, "", "{line}");
        assert_eq!(line.lines().count(), 1, "{line}");
        assert!(line.contains("question is not told"), "{line}");
        assert!(line.contains(&self.cause), "{line}");
        assert!(!line.contains("s3cret"), "{line}");
        assert!(
            ran.lasted < LONGEST_TIME_TO_THE_END + ROOM_OF_A_BUSY_COMPUTER,
            "{:?}",
            ran.lasted
        );
        assert_eq!(
            self.waiting.session.server.arrivals_since_the_last_look(),
            [""; 0]
        );
    }
}

fn event_with_a_secret() -> String {
    event_with("Bash", r#"{"command":"s3cret"}"#)
}

#[test]
fn the_event_cannot_be_read() {
    let refusal = Refusal::that_names("event");

    refusal.assert_for(
        r#"{"tool_input":{"command":"s3cret""#,
        &mut refusal.waiting.hook_that_runs(["ask", W]),
    );
}

#[test]
fn no_process_of_the_session() {
    let mut ended = OpenSession::new();
    ended.is_killed();
    for number in [None, Some(ended.number())] {
        let refusal = Refusal::that_names("CLAUDE_PID");
        let mut command = refusal.waiting.hook_that_runs(["ask", W]);
        command.env_remove(PROCESS);

        refusal.assert_for(
            &event_with_a_secret(),
            command.envs(number.map(|number| (PROCESS, number))),
        );
    }
}

#[test]
fn a_work_that_no_run_took() {
    let refusal = Refusal::that_names(ANOTHER_WORK);

    refusal.assert_for(
        &event_with_a_secret(),
        &mut refusal.waiting.hook_that_runs(["ask", ANOTHER_WORK]),
    );
}

#[test]
fn a_file_stands_where_the_questions_are_kept() {
    let refusal = Refusal::that_names(".hivemind/questions");
    let waiting = &refusal.waiting;
    fs::write(waiting.session.computer.folder().join("questions"), "").unwrap();

    refusal.assert_for(
        &event_with_a_secret(),
        &mut waiting.hook_that_runs(["ask", W]),
    );
}
