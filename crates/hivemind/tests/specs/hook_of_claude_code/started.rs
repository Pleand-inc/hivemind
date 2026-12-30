#![cfg(test)]

use std::fs::{self, File};

use crate::companions::{OpenSession, hook_of, hook_on};
use crate::hook_of_claude_code::{
    ATTENDED, assert_done, companions_of, one_companion_of, said_at_a_start,
};
use crate::processes::{is_running, kill, processes_with_the_file, wait_until};
use crate::runs::{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT, copy_of_hivemind_in, ran_with, start};
use crate::session::Session;
use crate::work::W;

#[test]
fn a_session_at_a_terminal_and_through_a_bridge() {
    for (attended, arguments) in [
        ("1", &[][..]),
        (
            "0",
            &["--print", "--sdk-url", "https://bridge.example/s/1"][..],
        ),
        (
            "0",
            &["--print", "--sdk-url=https://bridge.example/s/1"][..],
        ),
    ] {
        let session = Session::that_waits_for_a_work();
        let open = OpenSession::with_the_arguments(arguments);

        let hook = ran_with(hook_on(&session.computer, &open.process).env(ATTENDED, attended));

        assert_eq!(said_at_a_start(&hook).to_the_person, None, "{arguments:?}");
        assert!(is_running(&one_companion_of(&open, &session.computer)));
    }
}

#[test]
fn the_event_comes_again() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let hivemind = copy_of_hivemind_in(computer.home());
    let open = OpenSession::new();
    let hook = || hook_of(&hivemind, computer, &open.process);

    let at_the_same_moment = [(); 2].map(|()| start(&mut hook()));
    for hook in at_the_same_moment {
        assert_done(&hook.ended());
    }
    wait_until("the end of the one that got no lock", || {
        companions_of(&open, computer).len() == 1
    });
    let companion = one_companion_of(&open, computer);
    assert_done(&ran_with(&mut hook()));

    assert_eq!(companions_of(&open, computer), [companion.as_str()]);
    assert_eq!(processes_with_the_file(&hivemind), [companion.as_str()]);
}

#[test]
fn another_hook_was_quicker() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let agent = &session.agent;
    let hivemind = agent.folder().join("hivemind");
    agent.write(
        &hivemind,
        &format!(
            r#"if [ "$1" = session ]; then
  echo $$ | tell began
  while [ ! -e "$here/held" ]; do sleep 0.01; done
  exit 1
fi
{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT}"#
        ),
    );
    let open = OpenSession::new();
    let hook = start(&mut hook_of(&hivemind, computer, &open.process));
    agent.told("began");

    let of_another_companion =
        File::open(computer.lock_of_the_companion_of(&open.process)).unwrap();
    of_another_companion.lock().unwrap();
    fs::write(agent.folder().join("held"), "").unwrap();

    assert_done(&hook.ended());
    of_another_companion.unlock().unwrap();
}

#[test]
fn the_companion_was_killed() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let open = OpenSession::new();
    assert_done(&ran_with(&mut hook_on(computer, &open.process)));
    let first = one_companion_of(&open, computer);
    kill(&first);
    wait_until("the end of the companion", || !is_running(&first));

    assert_done(&ran_with(&mut hook_on(computer, &open.process)));

    assert_ne!(one_companion_of(&open, computer), first);
}

#[test]
fn the_companion_of_the_session_of_a_work_ends_at_its_first_look() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let open = OpenSession::new();
    computer.holds_a_session_of(W, open.process.clone());

    for _ in 0..20 {
        assert_done(&ran_with(&mut hook_on(computer, &open.process)));

        wait_until("the end of the companion", || {
            companions_of(&open, computer).is_empty()
        });
    }
}
