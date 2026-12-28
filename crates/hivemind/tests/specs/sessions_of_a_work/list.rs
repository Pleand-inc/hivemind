#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::{self, Command, Stdio};
use std::thread;
use std::time::Duration;

use tempfile::TempDir;

use super::given::PUT_THERE_BY_MACOS;
use crate::agent::{LIST_THE_SESSIONS, TestAgent};
use crate::computer::Computer;
use crate::processes::{is_running, kill, numbers_of_the_open_files_of, processes_with_the_file};
use crate::runs::{
    PATH, computer_of, copy_of_hivemind_in, ran_on, ran_with, run_of, run_on, start,
};
use crate::server::{ASKED_FOR_A_WORK, TestServer, told_a_failed_start_of, told_a_session_of};
use crate::work::{KEY, W};

const PRINT_WHAT_CLAUDE_CODE_PRINTS: &str = "
leave_a_session > /dev/null
echo 'Starting background service…'
echo 'backgrounded · 7c5dcf5d'
echo '  claude attach 7c5dcf5d    open in this terminal'
echo '0a1b2c3d-1 0a1b2c3d_2 0a1b2c3d3 0a1b2c3dx 1-0a1b2c3d 2_0a1b2c3d 30a1b2c3d x0a1b2c3d'
echo 0a1b2c3d >&2";
const LIST_WITHOUT_A_PROCESS_FOR_5_SECONDS: &str = r#"
[ -e "$here/first" ] || date +%s | tell first
if [ $(($(date +%s) - $(cat "$here/first"))) -lt 6 ]; then
  echo '[{"id":"7c5dcf5d"}]'
  exit 0
fi"#;
const TELL_WHAT_IT_GETS: &str = r#"
if ! [ -e "$here/process" ]; then
  printf '%s\n' "$@" | tell arguments
  pwd -P | tell folder
  env | tell environment
  cat | tell input
  echo $$ | tell process
  exec sleep 3
fi"#;
const NOT_FROM_THE_RUN: [&str; 5] = ["PWD", "OLDPWD", "SHLVL", "_", PUT_THERE_BY_MACOS];

struct Case {
    called: &'static str,
    agent: TestAgent,
    list: PathBuf,
}

fn case_with(called: &'static str, agent: TestAgent) -> Case {
    let list = agent.program_of_the_list();
    Case {
        called,
        agent,
        list,
    }
}

fn case_whose_list_runs(called: &'static str, script: &str) -> Case {
    let agent = TestAgent::that_starts_a_session();
    agent.lists_with(script);
    case_with(called, agent)
}

fn assert_that_no_session_is_found(case: &Case) {
    let called = case.called;
    let server = TestServer::that_gives_w();
    let computer = computer_of(&server, &case.agent);
    computer.replace_in_the_settings(
        case.agent.program_of_the_list().to_str().unwrap(),
        case.list.to_str().unwrap(),
    );
    let around = TempDir::new().unwrap();
    let hivemind = copy_of_hivemind_in(around.path());

    let ran = ran_with(&mut run_of(&hivemind, &computer));

    let limits = Duration::from_secs(30)..Duration::from_secs(35);
    assert!(limits.contains(&ran.lasted), "{called}: {:?}", ran.lasted);
    assert_eq!(ran.status, Some(1), "{called}");
    assert_eq!(ran.output, "", "{called}");
    let errors = ran.errors();
    assert!(
        errors.contains("No session was found in the list"),
        "{called}: {errors}"
    );
    assert!(
        errors.contains(case.list.to_str().unwrap()),
        "{called}: {errors}"
    );
    assert_eq!(processes_with_the_file(&hivemind), [""; 0], "{called}");
    assert_eq!(computer.record_of(W).session, None, "{called}");
    assert_eq!(
        server.seen().said(),
        [
            ASKED_FOR_A_WORK,
            &told_a_failed_start_of(W, "outcome-unknown")
        ],
        "{called}"
    );
}

fn agent_that_prints(text: &str) -> TestAgent {
    TestAgent::that_runs(&format!("echo '{text}'"))
}

#[test]
fn what_claude_code_prints() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_runs(PRINT_WHAT_CLAUDE_CODE_PRINTS);
    let another = process::id();
    agent.lists_with(&format!(
        r#"read -r _ process < "$here/sessions"
cat << LIST
[{{"id":"open","kind":"background"}},
 {{"pid":{another},"kind":"interactive"}},
 {{"id":"7c5dcf5","pid":{another}}},
 {{"id":"0a1b2c3d","pid":{another}}},
 {{"id":"7c5dcf5d","pid":$process,"state":"working"}}]
LIST"#
    ));
    let computer = computer_of(&server, &agent);

    assert_eq!(ran_on(&computer).status, Some(0));

    let session = computer.record_of(W).session.unwrap();
    assert_eq!(session.id, "7c5dcf5d");
    assert_eq!(
        session.process.number.to_string(),
        agent.process_of_the_session()
    );
    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK, &told_a_session_of(W)]
    );
}

#[test]
fn the_process_comes_later() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    agent.lists_with(&format!(
        "{LIST_WITHOUT_A_PROCESS_FOR_5_SECONDS}\n{LIST_THE_SESSIONS}"
    ));

    let ran = ran_on(&computer_of(&server, &agent));

    assert_eq!(ran.status, Some(0));
    let limits = Duration::from_secs(5)..Duration::from_secs(10);
    assert!(limits.contains(&ran.lasted), "{:?}", ran.lasted);
    assert_eq!(
        server.seen().said(),
        [ASKED_FOR_A_WORK, &told_a_session_of(W)]
    );
}

#[test]
fn a_session_that_the_list_does_not_give_is_not_found() {
    let of_two_sessions = agent_that_prints("7c5dcf5d after 0a1b2c3d");
    let of_a_dead_process = agent_that_prints("7c5dcf5d");
    let of_a_process_that_nobody_collected = agent_that_prints("7c5dcf5d");
    let mut collected = Command::new("true").spawn().unwrap();
    collected.wait().unwrap();
    let mut not_collected = Command::new("sleep")
        .arg("60")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    not_collected.kill().unwrap();
    of_two_sessions.lists("7c5dcf5d", process::id());
    of_two_sessions.lists("0a1b2c3d", process::id());
    of_a_dead_process.lists("7c5dcf5d", collected.id());
    of_a_process_that_nobody_collected.lists("7c5dcf5d", not_collected.id());
    let that_prints_nothing = TestAgent::that_runs("leave_a_session > /dev/null");
    let without_a_list = Case {
        list: PathBuf::from("/does/not/exist"),
        ..case_with("no program", TestAgent::that_starts_a_session())
    };
    let that_runs_on = case_whose_list_runs(
        "60 seconds",
        "sleep 60 &\necho $! | tell child\necho $$ | tell process\nwait",
    );
    let cases = [
        case_with("two sessions in the output", of_two_sessions),
        case_with("a dead process", of_a_dead_process),
        case_with("nobody collected", of_a_process_that_nobody_collected),
        case_with("no output", that_prints_nothing),
        case_whose_list_runs("ends with 1", &format!("{LIST_THE_SESSIONS}\nexit 1")),
        case_whose_list_runs("a broken list", "printf '{'"),
        case_whose_list_runs("no list", r#"printf '{"id":"7c5dcf5d"}'"#),
        case_whose_list_runs("no session", "printf '[]'"),
        without_a_list,
        that_runs_on,
    ];

    thread::scope(|scope| {
        for case in &cases {
            scope.spawn(|| assert_that_no_session_is_found(case));
        }
    });

    let agent = &cases.last().unwrap().agent;
    for name in ["process", "child"] {
        assert!(!is_running(&agent.process(name)), "{name}");
    }
    not_collected.wait().unwrap();
}

fn variables_in(environment: &str) -> BTreeMap<&str, &str> {
    environment
        .lines()
        .map(|line| line.split_once('=').unwrap())
        .filter(|(name, _)| !NOT_FROM_THE_RUN.contains(name))
        .collect()
}

fn assert_that_the_program_of_the_list_gets_no_more_than_the_agent(
    agent: &TestAgent,
    computer: &Computer,
) {
    let open_files = numbers_of_the_open_files_of(&agent.process("process"));
    assert_eq!(open_files, [0, 1, 2]);
    assert_eq!(agent.told("arguments"), "--all\na b\n");
    assert_eq!(agent.told("folder"), "/\n");
    assert_eq!(agent.told("input"), "");
    let environment = agent.told("environment");
    assert_eq!(
        variables_in(&environment),
        BTreeMap::from([
            ("EMPTY", ""),
            ("HOME", computer.home().to_str().unwrap()),
            ("PATH", PATH),
        ])
    );
    for told in ["arguments", "environment"] {
        let told = agent.told(told);
        assert!(!told.contains(KEY), "{told}");
        assert!(!told.contains("Move the button to the left"), "{told}");
    }
}

#[test]
fn what_the_program_of_the_list_gets_from_a_run_and_from_a_watcher() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    agent.lists_with(&format!("{TELL_WHAT_IT_GETS}\n{LIST_THE_SESSIONS}"));
    let computer = computer_of(&server, &agent);
    computer.replace_in_the_settings(r#"/list"]"#, r#"/list","--all","a b"]"#);
    let projects = TempDir::new().unwrap();

    let run = start(
        run_on(&computer)
            .current_dir(projects.path())
            .env("EMPTY", ""),
    );
    assert_that_the_program_of_the_list_gets_no_more_than_the_agent(&agent, &computer);
    assert_eq!(run.ended().status, Some(0));

    for told in ["process", "arguments", "folder", "environment", "input"] {
        fs::remove_file(agent.folder().join(told)).unwrap();
    }
    kill(&agent.process_of_the_session());
    assert_that_the_program_of_the_list_gets_no_more_than_the_agent(&agent, &computer);
}

#[test]
fn a_list_that_failed_is_asked_for_again() {
    let server = TestServer::that_gives_w();
    let agent = TestAgent::that_starts_a_session();
    agent.lists_with(&format!(
        r#"[ -e "$here/asked" ] || {{ echo yes | tell asked; exit 1; }}
{LIST_THE_SESSIONS}"#
    ));

    assert_eq!(ran_on(&computer_of(&server, &agent)).status, Some(0));
}
