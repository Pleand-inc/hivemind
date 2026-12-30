#![cfg(test)]

use std::fs;
use std::thread;
use std::time::Duration;

use hivemind::record::State;

use crate::agent::TestAgent;
use crate::companions::{Accompanied, OpenSession, hook_of};
use crate::computer::{Computer, PROGRAM, give};
use crate::hook_of_claude_code::{assert_done, companions_of, settings_with_the_hook_of};
use crate::processes::{LONGEST_WAIT, is_running, wait_until};
use crate::quick_watcher::said_in;
use crate::runs::{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT, start};
use crate::server::{Reply, heartbeat_of, told_a_session_of, told_as_completed};
use crate::session::{Session, assert_taken};
use crate::session_on_the_record::S;
use crate::work::W;

const END_OF_A_COMPANION: Duration = Duration::from_secs(12);
const TIME_FOR_A_ROUND: Duration = Duration::from_secs(5);
const TIME_OF_A_HEARTBEAT: Duration = Duration::from_secs(75);

fn assert_that_two_companions_end_while_the_settings_are(text: &str, status: i32) {
    assert_that_two_companions_end(status, |computer| {
        computer.keeps_as_settings_of_claude_code(text);
    });
}

fn assert_that_two_companions_end(status: i32, change: impl FnOnce(&Computer)) {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    computer.allows_at_work(2);
    session.server.gets(Reply::with_w());
    let mut two = [(); 2].map(|()| Accompanied::on(computer));
    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    computer.waits_for_the_end_of_the_round();
    change(computer);

    let ran = computer.runs_the_hook_command("remove");

    let so_that_the_test_can_remove_it = computer.settings_of_claude_code();
    give(so_that_the_test_can_remove_it.parent().unwrap(), 0o700);
    assert_eq!(ran.status, Some(status), "{}", ran.errors());
    for open in &mut two {
        open.wait_for_the_end_of_the_companion(END_OF_A_COMPANION);
    }
    let heartbeat = heartbeat_of(W);
    for _ in 0..2 {
        let arrivals = session
            .server
            .arrivals_until(&heartbeat, TIME_OF_A_HEARTBEAT);
        assert_eq!(said_in(&arrivals), [&heartbeat]);
    }
    assert!(is_running(&session.agent.process_of_the_session()));
    for open in &two {
        assert!(is_running(&open.session.number()));
    }
}

#[test]
fn two_sessions_are_open() {
    thread::scope(|scope| {
        for (text, status) in [
            (settings_with_the_hook_of(PROGRAM), 0),
            ("{}".to_owned(), 0),
            ("[]".to_owned(), 1),
        ] {
            scope.spawn(move || {
                assert_that_two_companions_end_while_the_settings_are(&text, status);
            });
        }
        scope.spawn(|| {
            assert_that_two_companions_end(1, |computer| {
                computer.keeps_as_settings_of_claude_code(&settings_with_the_hook_of(PROGRAM));
                let file = computer.settings_of_claude_code();
                give(&file, 0o400);
                give(file.parent().unwrap(), 0o500);
            });
        });
    });
}

#[test]
fn a_hook_is_starting_a_companion() {
    let session = Session::that_waits_for_a_work();
    let computer = &session.computer;
    let agent = &session.agent;
    let hivemind = agent.folder().join("hivemind");
    agent.write(
        &hivemind,
        &format!(
            r#"if [ "$1" = session ]; then
  echo $$ | tell began
  while [ ! -e "$here/removed" ]; do sleep 0.01; done
fi
{HIVEMIND_THAT_WAS_CALLED_AS_THIS_SCRIPT}"#
        ),
    );
    let open = OpenSession::new();
    let hook = start(&mut hook_of(&hivemind, computer, &open.process));
    agent.told("began");

    assert_done(&computer.runs_the_hook_command("remove"));
    fs::write(agent.folder().join("removed"), "").unwrap();

    assert_done(&hook.ended());
    let arrivals = session.server.arrivals_within(TIME_FOR_A_ROUND);
    assert_eq!(said_in(&arrivals), [format!("GET /works?session={S} ")]);
    assert_eq!(companions_of(&open, computer), [""; 0]);
    assert!(!is_running(&agent.process("began")));
    assert!(is_running(&open.number()));
}

#[test]
fn a_round_waits_for_its_turn() {
    let session = Session::of_a_server_that_goes_on_after(
        vec![Reply::taken_after(Duration::from_secs(8))],
        TestAgent::that_starts_a_session(),
    );
    session.computer.told_the_start_of(W, State::Started);
    let command = session.starts(&["complete", W]);
    assert_eq!(session.server.next_arrival(), told_as_completed(W));
    let mut open = Accompanied::on(&session.computer);
    wait_until("the lock of the run", || {
        session.computer.own().holds_a_lock("lock").unwrap()
    });

    let ran = session.computer.runs_the_hook_command("remove");

    assert_eq!(ran.status, Some(0), "{}", ran.errors());
    open.wait_for_the_end_of_the_companion(LONGEST_WAIT);
    assert_taken(&command.ended());
    assert_eq!(session.server.arrivals_since_the_last_look(), [""; 0]);
    assert!(is_running(&open.session.number()));
}
