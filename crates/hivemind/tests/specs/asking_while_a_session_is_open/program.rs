#![cfg(test)]

use std::fs;
use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::companions::{OpenSession, PROGRAM_OF_THE_COMPANION, hook_of, quick_companion_on};
use crate::processes::{LONGEST_WAIT, processes_with_the_file};
use crate::quick_watcher::{said_in, seconds};
use crate::runs::{
    HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT, copy_of_hivemind_in, in_the_environment_of_a_test,
    ran_with,
};
use crate::server::{Reply, told_a_session_of};
use crate::session::Session;
use crate::work::W;

const TIME_FOR_A_LOOK: Duration = Duration::from_secs(12);

#[test]
fn the_program_was_deleted_and_is_there_again() {
    let session = Session::that_waits_for_a_work();
    let program = copy_of_hivemind_in(session.computer.home());
    let aside = program.with_extension("aside");
    let open = OpenSession::new();
    let mut companion = quick_companion_on(&session.computer, &open.process);
    let _open = open.accompanied_by(companion.env(PROGRAM_OF_THE_COMPANION, &program));
    session.next_question();

    fs::rename(&program, &aside).unwrap();
    session.server.gets(Reply::with_w());

    let meanwhile = session.server.arrivals_within(seconds(60));
    assert_eq!(said_in(&meanwhile), [""; 0]);
    let met = session.computer.text_of_the_last_round();
    assert!(met.contains(program.to_str().unwrap()), "{met}");
    fs::rename(&aside, &program).unwrap();
    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
}

#[test]
fn an_update_while_a_session_is_open() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let program = copy_of_hivemind_in(computer.home());
    let open = OpenSession::new();
    computer.wants_a_companion_of(&open.process);
    let mut first = Command::new(&program);
    first.args(["session", "accompany", &open.number()]);
    let mut first = open.accompanied_by(&mut in_the_environment_of_a_test(computer, first));
    session.next_question();

    let newer = program.with_extension("newer");
    session.agent.write(
        &newer,
        &format!("echo \"$@\" | tell ran\n{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT}"),
    );
    fs::rename(newer, &program).unwrap();
    let second = OpenSession::new();
    let hook = ran_with(&mut hook_of(&program, computer, &second.process));

    assert_eq!(hook.status, Some(0), "{}{}", hook.output, hook.errors());
    assert_eq!(
        session.agent.told("ran").trim(),
        format!("session accompany {}", second.number())
    );
    thread::sleep(TIME_FOR_A_LOOK);
    assert!(first.has_its_companion());
    let lock = computer.lock_of_the_companion_of(&first.session.process);
    assert_eq!(
        processes_with_the_file(&lock),
        [first.companion().to_string()]
    );
}
