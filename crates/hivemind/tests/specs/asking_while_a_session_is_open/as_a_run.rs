#![cfg(test)]

use std::path::Path;
use std::process;
use std::thread;
use std::time::Duration;

use hivemind::agent::text_of_the_start;
use hivemind::process::Process;
use hivemind::record::State;
use hivemind::requests::SessionStep;

use crate::agent::{TELL_THE_PROCESS_AND_WAIT, TestAgent};
use crate::companions::{Accompanied, OpenSession, companion_on, quick_companion_on};
use crate::computer::PROGRAM;
use crate::processes::{LONGEST_WAIT, is_running, kill, numbers_of_the_open_files_of};
use crate::quick_watcher::{said_in, seconds};
use crate::requests_to_the_server::certificates::Authority;
use crate::requests_to_the_server::redirects::redirect;
use crate::runs::{computer_at, computer_of, shell_on};
use crate::server::{
    ASKED_FOR_A_WORK, Reply, TestServer, told_a_failed_start_of, told_a_session_of,
    told_as_completed, told_the_end_of_the_session_of,
};
use crate::session::{Session, assert_taken};
use crate::work::{KEY, W, answer_with_w_held_for, w};

const TIME_FOR_A_ROUND: Duration = Duration::from_secs(5);
const TELLS_WHAT_IT_GETS: &str = r#"
for last; do :; done
printf '%s' "$last" | tell text
printf '%s\n' "$@" | tell arguments
env | tell environment
umask | tell umask
pwd -P | tell folder
echo $$ | tell process
exec sleep 20"#;

fn session_that_is_given_w(answer: Reply, agent: TestAgent) -> Session {
    Session::of_a_server_that_goes_on_after(vec![answer], agent)
}

#[test]
fn the_taking_is_off() {
    for (from, to) in [
        (r#""take":true,"#, ""),
        (r#""take":true"#, r#""take":false"#),
    ] {
        let session = Session::that_waits_for_a_work();
        session.computer.told_the_start_of(W, State::Started);
        session.computer.change_the_record_of(W, |record| {
            record.steps.keep(&SessionStep::WorkCompleted);
        });
        session.server.gets(Reply::with_another_work());
        session.computer.replace_in_the_settings(from, to);

        let mut open = Accompanied::quickly_on(&session.computer);

        let arrivals = session.server.arrivals_within(seconds(40));
        assert_eq!(said_in(&arrivals), [""; 0], "{to}");
        assert_eq!(session.agent.works_started(), [""; 0], "{to}");
        assert!(open.has_its_companion(), "{to}");
    }
}

#[test]
fn the_server_gives_a_work_twice() {
    let session = Session::that_waits_for_a_work();
    session.computer.allows_at_work(2);
    session.server.gets(Reply::with_w());
    session.server.gets(Reply::with_w());

    let _open = Accompanied::quickly_on(&session.computer);

    let step = told_a_session_of(W);
    for _ in 0..2 {
        let arrivals = session.server.arrivals_until(&step, LONGEST_WAIT);
        assert_eq!(said_in(&arrivals), [ASKED_FOR_A_WORK, &step]);
    }
    assert_eq!(session.agent.works_started(), [W]);
}

#[test]
fn the_companion_was_killed_while_the_agent_started() {
    let session = session_that_is_given_w(
        Reply::with_w(),
        TestAgent::that_runs(TELL_THE_PROCESS_AND_WAIT),
    );
    let mut open = Accompanied::quickly_on(&session.computer);
    let agent = session.agent.process("process");
    open.loses_its_companion();
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);

    let mut again = quick_companion_on(&session.computer, &open.session.process);
    let _again = OpenSession::new().accompanied_by(&mut again);

    let arrivals = session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
    let still_ran = is_running(&agent);
    kill(&agent);
    assert!(still_ran);
    assert_eq!(
        said_in(&arrivals),
        [
            &told_a_failed_start_of(W, "outcome-unknown"),
            ASKED_FOR_A_WORK
        ]
    );
    assert_eq!(session.agent.works_started(), [W]);
}

#[test]
fn the_computer_was_started_again() {
    let session = Session::that_waits_for_a_work();
    let of_this_test = Process::with_the_number(process::id()).unwrap();
    let gone = Process {
        began: of_this_test.began - 1,
        ..of_this_test
    };
    session.computer.holds_a_session_of(W, gone);

    let _open = Accompanied::on(&session.computer);

    let end = told_the_end_of_the_session_of(W);
    session.server.arrivals_until(&end, Duration::from_secs(60));
}

#[test]
fn a_redirect_to_a_second_server() {
    let second = TestServer::that_gives_w();
    let address = format!("{}/holds", second.address());
    let session =
        session_that_is_given_w(redirect(307, &address), TestAgent::that_starts_a_session());

    let _open = Accompanied::on(&session.computer);

    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);
    thread::sleep(TIME_FOR_A_ROUND);
    assert_eq!(second.seen().connections, 0);
}

#[test]
fn a_certificate_that_the_system_does_not_trust() {
    let server = Authority::new().server_for("localhost");
    let agent = TestAgent::that_starts_a_session();
    let computer = computer_at(&server.address_over_tls(), &agent);

    let _open = Accompanied::on(&computer);

    thread::sleep(TIME_FOR_A_ROUND * 2);
    let seen = server.seen();
    assert_eq!(seen.connections, 1);
    assert_eq!(seen.requests.len(), 0);
}

#[test]
fn the_variable_of_a_proxy() {
    let session = Session::that_waits_for_a_work();
    let second = TestServer::that_gives_w();
    let open = OpenSession::new();
    let mut companion = companion_on(&session.computer, &open.process);

    let _open = open.accompanied_by(companion.env("ALL_PROXY", second.address()));

    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);
    assert_eq!(second.seen().connections, 0);
}

#[test]
fn a_hold_that_is_too_short() {
    let session = session_that_is_given_w(
        Reply::of(200, &answer_with_w_held_for(29)),
        TestAgent::that_starts_a_session(),
    );

    let _open = Accompanied::on(&session.computer);

    session
        .server
        .arrivals_until(&told_a_failed_start_of(W, "hold-too-short"), LONGEST_WAIT);
    assert_eq!(session.agent.works_started(), [""; 0]);
}

#[test]
fn an_agent_that_does_not_end() {
    let session = session_that_is_given_w(
        Reply::with_w(),
        TestAgent::that_runs("echo $$ | tell process\nexec sleep 40"),
    );

    let _open = Accompanied::on(&session.computer);

    let step = told_a_failed_start_of(W, "outcome-unknown");
    let arrivals = session.server.arrivals_until(&step, LONGEST_WAIT);
    let gone = arrivals[1].at - arrivals[0].at;
    let limits = Duration::from_secs(30)..Duration::from_secs(39);
    assert!(limits.contains(&gone), "{gone:?}");
    assert!(!is_running(&session.agent.process("process")));
}

#[test]
fn a_command_waits_for_its_answer_when_a_round_is_due() {
    let held_back = Duration::from_secs(5);
    let session = session_that_is_given_w(
        Reply::taken_after(held_back),
        TestAgent::that_starts_a_session(),
    );
    session.computer.told_the_start_of(W, State::Started);
    let command = session.starts(&["complete", W]);
    let told = session
        .server
        .arrivals_until(&told_as_completed(W), LONGEST_WAIT);

    let _open = Accompanied::on(&session.computer);

    let asked = session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, LONGEST_WAIT);
    assert_eq!(said_in(&asked), [ASKED_FOR_A_WORK]);
    let gone = asked[0].at - told[0].at;
    assert!(gone >= held_back, "{gone:?}");
    assert_taken(&command.ended());
}

#[test]
fn what_the_agent_gets() {
    let server = TestServer::that_goes_on_after(vec![Reply::with_w()]);
    let agent = TestAgent::that_runs(TELLS_WHAT_IT_GETS);
    let computer = computer_of(&server, &agent);
    let open = OpenSession::new();
    computer.wants_a_companion_of(&open.process);
    let mut companion = shell_on(
        &computer,
        &format!(
            "umask 027; export MARK=7; exec 9<\"$HOME/.hivemind/key\"; exec '{PROGRAM}' session accompany {}",
            open.number()
        ),
    );

    let _open = open.accompanied_by(&mut companion);

    let process = agent.process("process");
    let open_files = numbers_of_the_open_files_of(&process);
    kill(&process);
    assert_eq!(open_files, [0, 1, 2]);
    assert_eq!(
        agent.told("text"),
        text_of_the_start(Path::new(PROGRAM), &w())
            .into_string()
            .unwrap()
    );
    assert_eq!(
        agent.told("folder").trim(),
        agent.folder().canonicalize().unwrap().to_str().unwrap()
    );
    assert_eq!(agent.told("umask").trim(), "0027");
    let environment = agent.told("environment");
    assert!(environment.lines().any(|line| line == "MARK=7"));
    for told in [&environment, &agent.told("arguments")] {
        assert!(!told.contains(KEY), "{told}");
    }
}

#[test]
fn a_run_is_at_work_when_a_session_is_opened() {
    let agent = TestAgent::that_starts_a_session_after("echo yes | tell started\nsleep 3");
    let session = session_that_is_given_w(Reply::with_w(), agent);
    session.computer.allows_at_work(2);
    let run = session.starts_to_take_work();
    session.agent.told("started");

    let _open = Accompanied::on(&session.computer);

    assert_eq!(run.ended().status, Some(0));
    let step = told_a_session_of(W);
    let of_the_run = session.server.arrivals_until(&step, LONGEST_WAIT);
    assert_eq!(said_in(&of_the_run), [ASKED_FOR_A_WORK, &step]);
    let of_the_round = session
        .server
        .arrivals_until(ASKED_FOR_A_WORK, Duration::from_secs(12));
    assert_eq!(said_in(&of_the_round), [ASKED_FOR_A_WORK]);
}
