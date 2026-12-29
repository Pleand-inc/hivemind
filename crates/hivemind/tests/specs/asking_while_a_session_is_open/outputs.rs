#![cfg(test)]

use std::thread;
use std::time::Duration;

use hivemind::take::LockOfTheRun;

use crate::agent::TestAgent;
use crate::companions::{OpenSession, hook_on};
use crate::computer::PROGRAM;
use crate::processes::{LONGEST_WAIT, is_running, kill};
use crate::runs::{computer_at, ran_with};
use crate::server::{Reply, TestServer, told_a_failed_start_of, told_a_session_of};
use crate::session::Session;
use crate::sessions_of_a_work::open_files::texts_under;
use crate::work::W;

const PRINTS_AND_FAILS: &str = "echo 'session 7c1f'\necho 'no login at /srv/ada' >&2\nexit 1";
const PRINTED: [&str; 2] = ["session 7c1f", "no login at /srv/ada"];
const LEAVES_A_PROCESS_THAT_WRITES_LATER: &str = "
(
  sleep 3
  printf 'still %s\\n' here
  printf 'still %s\\n' here >&2
  exec sleep 60
) &
echo $! | tell left";

fn session_with_a_companion_of_a_hook(agent: TestAgent) -> (Session, OpenSession) {
    let session = Session::of_a_server_that_goes_on_after(vec![Reply::with_w()], agent);
    let open = OpenSession::new();
    let hook = ran_with(&mut hook_on(&session.computer, &open.process));
    assert_eq!(hook.status, Some(0), "{}{}", hook.output, hook.errors());
    (session, open)
}

#[test]
fn an_agent_that_fails() {
    let (session, _open) =
        session_with_a_companion_of_a_hook(TestAgent::that_runs(PRINTS_AND_FAILS));

    session
        .server
        .arrivals_until(&told_a_failed_start_of(W, "agent-failed"), LONGEST_WAIT);

    let kept = texts_under(&session.computer.folder()).concat();
    for text in PRINTED {
        assert!(!kept.contains(text), "{kept}");
    }
}

#[test]
fn what_a_round_says_of_an_agent_that_failed() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(PRINTS_AND_FAILS);
    let computer = computer_at(&server.address(), &agent);

    let round = LockOfTheRun::on_this_computer(computer.own())
        .unwrap()
        .run(PROGRAM.into());

    let says = round.end.unwrap_err().to_string();
    let program = format!("{:?}", agent.program());
    let folder = format!("in {},", agent.folder().display());
    for text in [&program, &folder] {
        assert!(says.contains(text), "{says}");
    }
    for text in PRINTED {
        assert!(!says.contains(text), "{says}");
    }
}

#[test]
fn what_the_agent_left_behind_writes_later() {
    let (session, _open) = session_with_a_companion_of_a_hook(
        TestAgent::that_starts_a_session_after(LEAVES_A_PROCESS_THAT_WRITES_LATER),
    );
    session
        .server
        .arrivals_until(&told_a_session_of(W), LONGEST_WAIT);
    let left = session.agent.process("left");

    thread::sleep(Duration::from_secs(8));

    let still_runs = is_running(&left);
    kill(&left);
    assert!(still_runs);
    for folder in [&session.computer.folder(), session.agent.folder()] {
        let texts = texts_under(folder).concat();
        assert!(!texts.contains("still here"), "{texts}");
    }
}
