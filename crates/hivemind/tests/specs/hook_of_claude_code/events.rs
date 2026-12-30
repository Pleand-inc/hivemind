#![cfg(test)]

use std::process::Stdio;
use std::time::{Duration, Instant};

use nix::pty::openpty;

use crate::companions::{OpenSession, hook_on, hook_with_a_closed_input_on};
use crate::hook_of_claude_code::{assert_done, companions_of, one_companion_of};
use crate::leaving_a_session::{assert_ends_without_a_word, left_with, told_the_leaving_of};
use crate::processes::output_before_the_longest_wait;
use crate::runs::{ran_with, start_with};
use crate::session::Session;
use crate::session_on_the_record::S;

const LONGEST_HOOK: Duration = Duration::from_secs(3);

fn asked_for_the_works() -> String {
    format!("GET /works?session={S} ")
}

fn session_that_takes_no_work() -> Session {
    let session = Session::that_waits_for_a_work();
    session.computer.takes_no_work();
    session
}

fn assert_was_a_start(session: &Session, open: &OpenSession) {
    one_companion_of(open, &session.computer);
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [asked_for_the_works()]
    );
}

#[test]
fn an_end_and_a_start() {
    let session = session_that_takes_no_work();
    let open = OpenSession::new();
    let hook = || hook_on(&session.computer, &open.process);

    assert_ends_without_a_word(&left_with(&mut hook()));

    assert_eq!(companions_of(&open, &session.computer), [""; 0]);
    assert_eq!(
        session.server.arrivals_since_the_last_look(),
        [told_the_leaving_of(S)]
    );
    let start = r#"{"hook_event_name":"SessionStart","source":"startup"}"#;
    assert_done(&start_with(start, &mut hook()).ended());
    assert_was_a_start(&session, &open);
}

#[test]
fn an_input_that_names_no_event() {
    let session = session_that_takes_no_work();
    for input in [
        "",
        "[]",
        r#"{"hook_event_name":"SessionEnd","reason":"prompt_input_exit""#,
        r#"{"reason":"prompt_input_exit"}"#,
        r#"{"hook_event_name":7}"#,
        r#"{"hook_event_name":"Stop","reason":"prompt_input_exit"}"#,
    ] {
        let open = OpenSession::new();

        let hook = start_with(input, &mut hook_on(&session.computer, &open.process)).ended();

        assert_done(&hook);
        assert!(hook.lasted < LONGEST_HOOK, "{input}: {:?}", hook.lasted);
        assert_was_a_start(&session, &open);
    }

    let open = OpenSession::new();
    let mut with_a_closed_input = hook_with_a_closed_input_on(&session.computer, &open.process);
    let hook = ran_with(&mut with_a_closed_input);
    assert_done(&hook);
    assert!(hook.lasted < LONGEST_HOOK, "{:?}", hook.lasted);
    assert_was_a_start(&session, &open);
}

#[test]
fn a_terminal_at_which_nobody_types() {
    let session = session_that_takes_no_work();
    let open = OpenSession::new();
    let terminal = openpty(None, None).unwrap();
    let began = Instant::now();
    let hook = hook_on(&session.computer, &open.process)
        .stdin(terminal.slave)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let hook = output_before_the_longest_wait(hook);

    assert!(began.elapsed() < LONGEST_HOOK, "{:?}", began.elapsed());
    assert_eq!(hook.status.code(), Some(0));
    assert_was_a_start(&session, &open);
}
