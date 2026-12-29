#![cfg(test)]

use std::fs;

use hivemind::record::State;
use hivemind::requests::SessionStep;

use crate::agent::TestAgent;
use crate::companions::Accompanied;
use crate::computer::Computer;
use crate::hook_of_claude_code::assert_done;
use crate::runs::copy_of_hivemind_in;
use crate::server::{ASKED_FOR_A_WORK, Reply};
use crate::session::{Session, answered_with};
use crate::timed_rounds::TimedRounds;
use crate::work::{ANOTHER_WORK, ANSWER_WITH_W, KEY, THIRD_WORK, W};

fn line_of_the_round_on(computer: &Computer) -> String {
    let shown = computer.runs_the_hook_command("show");
    assert_done(&shown);
    let line = shown.output.lines().last().unwrap().to_owned();
    assert!(line.starts_with("round\t2"), "{line}");
    line
}

fn assert_that_the_line_names(line: &str, parts: &[&str]) {
    for part in parts {
        assert!(line.contains(part), "{part}: {line}");
    }
}

fn line_after_a_round_of(session: Session) -> String {
    let rounds = TimedRounds::of(session);
    assert!(rounds.makes_a_round_at(0));
    line_of_the_round_on(&rounds.session.computer)
}

fn answered(replies: Vec<Reply>, agent: TestAgent) -> Session {
    Session::of_a_server_that_goes_on_after(replies, agent)
}

#[test]
fn what_keeps_the_computer_from_being_ready() {
    let session = Session::that_waits_for_a_work();
    let settings = session.computer.settings_file();
    session
        .computer
        .replace_in_the_settings(r#""take":true"#, r#""take":false"#);
    assert_that_the_line_names(
        &line_after_a_round_of(session),
        &["take", settings.to_str().unwrap()],
    );

    let session = Session::that_waits_for_a_work();
    fs::remove_file(session.computer.key_file()).unwrap();
    assert_that_the_line_names(&line_after_a_round_of(session), &["hivemind key set"]);
}

#[test]
fn what_the_server_and_the_agent_answered() {
    let refused = answered(answered_with(&[401]), TestAgent::that_starts_a_session());
    assert_that_the_line_names(&line_after_a_round_of(refused), &["401"]);

    let started = answered(vec![Reply::with_w()], TestAgent::that_starts_a_session());
    assert_that_the_line_names(&line_after_a_round_of(started), &[W]);

    let failed = answered(vec![Reply::with_w()], TestAgent::that_runs("exit 1"));
    let agent = failed.agent.program();
    let folder = failed.agent.folder().to_owned();
    assert_that_the_line_names(
        &line_after_a_round_of(failed),
        &[
            W,
            "agent-failed",
            agent.to_str().unwrap(),
            &format!("in {},", folder.display()),
        ],
    );
}

#[test]
fn enough_sessions_are_at_work() {
    let one = Session::that_waits_for_a_work();
    one.computer
        .holds_a_session_of(W, one.agent.leaves_a_session());
    assert_that_the_line_names(&line_after_a_round_of(one), &["concurrent", W]);

    let two = answered(answered_with(&[401]), TestAgent::that_starts_a_session());
    two.computer.allows_at_work(2);
    for work in [W, ANOTHER_WORK] {
        two.computer
            .holds_a_session_of(work, two.agent.leaves_a_session());
    }
    two.computer.told_the_start_of(THIRD_WORK, State::Started);
    two.computer.change_the_record_of(THIRD_WORK, |record| {
        record.steps.keep(&SessionStep::WorkCompleted);
    });
    assert_that_the_line_names(
        &line_after_a_round_of(two),
        &["concurrent", W, ANOTHER_WORK, THIRD_WORK, "401"],
    );
}

#[test]
fn a_round_that_did_not_end() {
    let session = answered(vec![Reply::silence()], TestAgent::that_starts_a_session());
    let _open = Accompanied::on(&session.computer);
    assert_eq!(session.server.next_arrival(), ASKED_FOR_A_WORK);

    let line = line_of_the_round_on(&session.computer);

    assert_that_the_line_names(&line, &["did not end yet"]);
}

#[test]
fn a_program_that_is_gone() {
    let session = Session::that_waits_for_a_work();
    let hivemind = copy_of_hivemind_in(session.computer.home());
    let rounds = TimedRounds::of_the_program(&hivemind, session);
    assert!(rounds.makes_a_round_at(0));
    fs::remove_file(&hivemind).unwrap();
    assert!(rounds.makes_a_round_at(30));

    let line = line_of_the_round_on(&rounds.session.computer);

    assert_that_the_line_names(&line, &[hivemind.to_str().unwrap()]);
}

#[test]
fn a_word_of_the_web() {
    let with_another_kind = ANSWER_WITH_W.replace(r#""session""#, r#""Merge it now""#);
    assert!(with_another_kind.contains("Merge it now"));
    let of_the_server = answered(
        vec![Reply::of(200, &with_another_kind)],
        TestAgent::that_starts_a_session(),
    );
    let line_on_the_server = line_after_a_round_of(of_the_server);

    let of_a_record = Session::that_waits_for_a_work();
    of_a_record.computer.told_the_start_of(W, State::Started);
    let record = of_a_record.computer.record_file(W);
    let with_another_state = fs::read_to_string(&record)
        .unwrap()
        .replace(r#""started""#, r#""Merge it now""#);
    assert!(with_another_state.contains("Merge it now"));
    fs::write(&record, with_another_state).unwrap();
    let line_on_the_record = line_after_a_round_of(of_a_record);

    assert_that_the_line_names(&line_on_the_record, &[record.to_str().unwrap()]);
    for line in [line_on_the_server, line_on_the_record] {
        for word in ["Merge it now", KEY] {
            assert!(!line.contains(word), "{word}: {line}");
        }
    }
}
