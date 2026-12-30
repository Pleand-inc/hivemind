#![cfg(test)]

use std::ffi::OsStr;
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;

use crate::computer::{Computer, PROGRAM};
use crate::conversation::{ASKED, WORDS, conversation_of, keep, typed};
use crate::runs::{Ran, computer_with, in_the_environment_of_a_test, ran_with, settings_with};
use crate::server::{Reply, Seen, TestServer};

pub const S: &str = "f06b9564-ce5c-4a33-83f4-94fa9bf3be6f";
pub const SESSION_OF_W: &str = "7c5dcf5d-1c0e-4b7e-8b1a-6f0d2a9c4e55";
pub const PRINTED: &str = "7c5dcf5d";
pub const NAME: &str = "move-the-button";
pub const EMPTY_LIST: &str = r#"{"yours":[],"others":[],"free":[]}"#;
pub const VARIABLE_OF_THE_SESSION: &str = "CLAUDE_CODE_SESSION_ID";
const NOT_KNOWN: &str = "It is not known whether the record was written";
const WROTE_NOTHING: &str = "This command wrote nothing";

const LEFT_IS_NOT_DONE_AND_RIGHT_IS: &str =
    r#","request":"Move it","parts":[{"text":"Left","done":false},{"text":"Right","done":true}]"#;

pub const START: Act = Act {
    word: "start",
    values: &["--what", "Move the button to the left"],
    state: "held",
    session: Some(S),
    request: "",
};
pub const OPEN: Act = Act {
    word: "open",
    values: &["--what", "Move the button to the left"],
    state: "open",
    session: None,
    request: "",
};
pub const CLAIM: Act = Act {
    word: "claim",
    values: &[],
    state: "held",
    session: Some(S),
    request: "",
};
pub const TAKING_OVER: Act = Act {
    values: &["--said", WORDS],
    ..CLAIM
};
pub const REQUEST: Act = Act {
    word: "request",
    values: &["--request", "Move it", "--part", "Left", "--part", "Right"],
    state: "held",
    session: Some(S),
    request: LEFT_IS_NOT_DONE_AND_RIGHT_IS,
};
pub const TICK: Act = Act {
    word: "tick",
    values: &["2"],
    state: "held",
    session: Some(S),
    request: LEFT_IS_NOT_DONE_AND_RIGHT_IS,
};
pub const UNTICK: Act = Act {
    word: "untick",
    values: &["1"],
    state: "held",
    session: Some(S),
    request: LEFT_IS_NOT_DONE_AND_RIGHT_IS,
};
pub const NOTE: Act = Act {
    word: "note",
    values: &["--progress", "Half of it"],
    state: "held",
    session: Some(S),
    request: "",
};
pub const RELEASE: Act = Act {
    word: "release",
    values: &[],
    state: "open",
    session: None,
    request: "",
};
pub const COMPLETE: Act = Act {
    word: "complete",
    values: &[],
    state: "done",
    session: Some(S),
    request: "",
};
pub const ON_A_REQUEST: [Act; 3] = [REQUEST, TICK, UNTICK];
pub const EACH_THAT_WRITES: [Act; 9] = [
    START, OPEN, CLAIM, REQUEST, TICK, UNTICK, NOTE, RELEASE, COMPLETE,
];
pub const COMMANDS: usize = EACH_THAT_WRITES.len() + 1;

#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub word: &'static str,
    pub values: &'static [&'static str],
    pub state: &'static str,
    pub session: Option<&'static str>,
    pub request: &'static str,
}

pub struct SessionOnTheRecord {
    pub server: TestServer,
    pub computer: Computer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counted {
    Done,
    Refused,
    Neither,
}

pub fn session_in_json(session: Option<&str>) -> String {
    session.map_or_else(|| "null".to_owned(), |session| format!("{session:?}"))
}

pub fn answer_with_the_work(work: &str) -> String {
    format!(r#"{{"work":{{{work}}}}}"#)
}

pub fn refused_with(word: &str, beside: &str) -> Reply {
    Reply::of(409, &format!(r#"{{"refused":"{word}"{beside}}}"#))
}

impl Act {
    pub fn on(self, name: &str) -> Vec<String> {
        [self.word, name]
            .into_iter()
            .chain(self.values.iter().copied())
            .map(str::to_owned)
            .collect()
    }

    pub fn words(self) -> Vec<String> {
        self.on(NAME)
    }

    pub fn words_with(self, more: &[&str]) -> Vec<String> {
        let mut words = self.words();
        words.extend(more.iter().map(|word| (*word).to_owned()));
        words
    }

    pub fn work_with(self, beside: &str) -> String {
        format!(
            r#""name":"{NAME}","state":"{}","session":{}{}{beside}"#,
            self.state,
            session_in_json(self.session),
            self.request
        )
    }

    pub fn done_with_the_request(self, request: &'static str) -> Reply {
        Self { request, ..self }.done()
    }

    pub fn answer_with(self, beside: &str) -> String {
        answer_with_the_work(&self.work_with(beside))
    }

    pub fn done_with(self, beside: &str) -> Reply {
        Reply::of(200, &self.answer_with(beside))
    }

    pub fn done(self) -> Reply {
        self.done_with("")
    }

    pub fn done_for(self, name: &str, session: &str) -> Reply {
        Reply::of(
            200,
            &self.answer_with("").replace(NAME, name).replace(S, session),
        )
    }
}

pub fn words_of_each_command() -> Vec<Vec<String>> {
    EACH_THAT_WRITES
        .map(Act::words)
        .into_iter()
        .chain([vec!["list".to_owned()]])
        .collect()
}

pub fn done_each() -> Vec<Reply> {
    EACH_THAT_WRITES
        .map(Act::done)
        .into_iter()
        .chain([Reply::of(200, EMPTY_LIST)])
        .collect()
}

pub fn address_at_which_nothing_listens() -> String {
    let closed = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    format!("http://{closed}")
}

pub fn computer_of_the_record_at(address: &str) -> Computer {
    computer_with(&settings_with(
        address,
        &["/nowhere/agent"],
        Path::new("/nowhere"),
    ))
}

pub fn command_in_no_session(
    computer: &Computer,
    words: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> Command {
    let mut command = Command::new(PROGRAM);
    command.arg("work").args(words);
    in_the_environment_of_a_test(computer, command)
}

pub fn command_in_the_session(
    session: impl AsRef<OsStr>,
    computer: &Computer,
    words: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> Command {
    let mut command = command_in_no_session(computer, words);
    command.env(VARIABLE_OF_THE_SESSION, session);
    command
}

impl SessionOnTheRecord {
    pub fn with(replies: Vec<Reply>) -> Self {
        let server = TestServer::with(replies);
        let computer = computer_of_the_record_at(&server.address());
        keep(&conversation_of(&computer), &[typed(ASKED)]);
        Self { server, computer }
    }

    pub fn that_reaches_no_server() -> Self {
        Self {
            server: TestServer::with(Vec::new()),
            computer: computer_of_the_record_at(&address_at_which_nothing_listens()),
        }
    }

    pub fn command(&self, words: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Command {
        command_in_the_session(S, &self.computer, words)
    }

    pub fn runs(&self, words: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Ran {
        ran_with(&mut self.command(words))
    }

    pub fn runs_in(
        &self,
        session: &str,
        words: impl IntoIterator<Item = impl AsRef<OsStr>>,
    ) -> Ran {
        ran_with(&mut command_in_the_session(session, &self.computer, words))
    }

    pub fn seen(self) -> Seen {
        self.server.seen()
    }

    pub fn bodies(self) -> Vec<String> {
        self.seen()
            .requests
            .into_iter()
            .map(|request| request.body)
            .collect()
    }

    pub fn said(self) -> Vec<String> {
        self.seen().said()
    }
}

pub fn assert_done(ran: &Ran) {
    let errors = ran.errors();
    assert_eq!(ran.status, Some(0), "{errors}");
    assert_eq!(errors, "");
}

pub fn line_of_a_failure(ran: &Ran) -> String {
    let errors = ran.errors();
    assert_eq!(ran.status, Some(1), "{errors}");
    assert_eq!(ran.output, "", "{errors}");
    let line = errors.strip_suffix('\n').unwrap();
    assert!(!line.contains(['\n', '\r']), "{errors}");
    line.to_owned()
}

pub fn assert_holds_each(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "{part:?} is not in {text}");
    }
}

pub fn line_of_a_refusal(ran: &Ran) -> String {
    let line = line_of_a_failure(ran);
    assert_holds_each(&line, &[NAME, WROTE_NOTHING]);
    line
}

pub fn counted(ran: &Ran) -> Counted {
    if ran.status == Some(0) {
        assert_done(ran);
        return Counted::Done;
    }
    let line = line_of_a_failure(ran);
    match (line.contains(WROTE_NOTHING), line.contains(NOT_KNOWN)) {
        (true, false) => Counted::Refused,
        (false, true) => Counted::Neither,
        (true, true) | (false, false) => panic!("{line}"),
    }
}

pub fn counted_after(reply: Reply, act: Act) -> Counted {
    counted_with(reply, &act.words())
}

pub fn counted_with(reply: Reply, words: &[String]) -> Counted {
    let session = SessionOnTheRecord::with(vec![reply]);
    let ran = session.runs(words);
    let seen = session.seen();
    assert_eq!(seen.connections, 1, "{}", ran.errors());
    counted(&ran)
}

pub fn body_with(values: &str) -> String {
    format!(r#"{{"session":"{S}",{values}}}"#)
}

pub fn listed(answer: &str) -> Ran {
    SessionOnTheRecord::with(vec![Reply::of(200, answer)]).runs(["list"])
}
