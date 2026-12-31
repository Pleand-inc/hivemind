#![cfg(test)]

use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Child, ChildStdin, Command, Stdio};

use hivemind::ended_sessions;
use hivemind::identifier::Identifier;
use hivemind::process::Process;

use crate::agent::TestAgent;
use crate::companions::{Accompanied, OpenSession, hook_on, quick_companion_on};
use crate::computer::Computer;
use crate::hook_of_claude_code::ATTENDED;
use crate::leaving_a_session::{assert_ends_without_a_word, ended_for, told_the_leaving_of};
use crate::processes::{end_what_is_left_of, kill, wait_until};
use crate::quick_watcher::seconds;
use crate::server::Reply;
use crate::session::Session;
use crate::session_on_the_record::{S, VARIABLE_OF_THE_SESSION};
use crate::signs_of_a_session::{IDLE, ListedSession, listed, sign_of, within};

pub const T: &str = "7d20c4b9-1f3e-4b7a-8c55-e2a9604d13fb";
pub const OTHER: &str = r#""other""#;
pub const THROUGH_A_BRIDGE: [&str; 2] = ["--sdk-url", "https://bridge.example/s/1"];
const START_THE_SESSION: &str = r#"exec 3<&0
/bin/sh -c 'read -r line' session "$@" <&3 &
echo $!
wait"#;

pub struct Bridge {
    child: Child,
    _input_of_the_session: Option<ChildStdin>,
    pub session: Process,
}

pub struct ArchivedSession {
    pub session: Session,
    pub open: Accompanied,
}

pub fn opened_through_a_bridge() -> OpenSession {
    OpenSession::with_the_arguments(&THROUGH_A_BRIDGE)
}

pub fn hook_of_t(computer: &Computer, process: &Process) -> Command {
    let mut hook = hook_on(computer, process);
    hook.env(ATTENDED, "0").env(VARIABLE_OF_THE_SESSION, T);
    hook
}

pub fn is_told_the_end_of_t(computer: &Computer, process: &Process) {
    let hook = ended_for(OTHER, &mut hook_of_t(computer, process));
    assert_ends_without_a_word(&hook);
}

pub fn keeps_a_note_of_the_end_of_s(computer: &Computer, process: &Process) {
    ended_sessions::keep(&computer.own(), process, &Identifier::of(S).unwrap()).unwrap();
}

pub fn without_works_answered(replies: Vec<Reply>) -> Session {
    let session =
        Session::of_a_server_that_goes_on_after(replies, TestAgent::that_starts_a_session());
    session.computer.takes_no_work();
    session
}

pub fn with_the_signs_of_t_in(process: &Process) -> Session {
    let ListedSession { session, .. } = ListedSession::new();
    session
        .agent
        .keeps_as_the_list(&[listed("idle", T, process)]);
    session
}

pub fn waits_for_a_sign_of_t(session: &Session) {
    assert_eq!(session.server.next_arrival(), sign_of(T, IDLE));
}

impl Bridge {
    pub fn with_a_session() -> Self {
        let mut child = Command::new("/bin/sh")
            .args(["-c", START_THE_SESSION, "bridge"])
            .args(THROUGH_A_BRIDGE)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut number = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut number)
            .unwrap();
        let session = Process::with_the_number(number.trim().parse().unwrap()).unwrap();
        wait_until("the shell of the session under the bridge", || {
            let arguments = session.arguments();
            arguments.is_some_and(|held| held.contains(&"session".into()))
        });
        Self {
            _input_of_the_session: child.stdin.take(),
            child,
            session,
        }
    }

    pub fn is_stopped(&mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }

    pub fn ends_its_session(&self) {
        kill(&self.session.number.to_string());
        wait_until("the end of the session under the bridge", || {
            !self.session.is_there()
        });
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        if self.session.is_there() {
            end_what_is_left_of(&[self.session.number.to_string()]);
        }
        self.is_stopped();
    }
}

impl ArchivedSession {
    pub fn before_its_end(session: Session) -> Self {
        let open = opened_through_a_bridge();
        let mut companion = quick_companion_on(&session.computer, &open.process);
        Self {
            open: open.accompanied_by(&mut companion),
            session,
        }
    }

    pub fn process(&self) -> &Process {
        &self.open.session.process
    }

    pub fn hook(&self) -> Command {
        hook_of_t(&self.session.computer, self.process())
    }

    pub fn ends_with_other(&mut self) {
        is_told_the_end_of_t(&self.session.computer, self.process());
        self.open.session.ends();
    }

    pub fn leavings_until_the_companion_ended(&mut self) -> Vec<String> {
        self.open.wait_for_the_end_of_the_companion(within(47));
        self.session
            .server
            .arrivals_within(seconds(5))
            .into_iter()
            .map(|arrival| arrival.said)
            .filter(|said| said.contains(r#""left""#))
            .collect()
    }
}

pub fn assert_lets_go_of_t(leavings: &[String]) {
    assert_eq!(leavings, [told_the_leaving_of(T)]);
}

pub fn assert_has_no_note_of_an_end(computer: &Computer) {
    assert_eq!(names_of_the_notes_of_ends(computer), [""; 0]);
}

pub fn names_of_the_notes_of_ends(computer: &Computer) -> Vec<String> {
    fs::read_dir(computer.folder().join("ended")).map_or_else(
        |_| Vec::new(),
        |entries| {
            entries
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect()
        },
    )
}
