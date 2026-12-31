#![cfg(test)]

use std::io::Write;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::processes::LONGEST_WAIT;
use crate::server::{Request, answer, answer_with};

pub const O: &str = "01890a5d-ac96-774b-bcce-b302099a8057";
pub const C: &str = "0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e12";
pub const TOLD_THAT_IT_RUNS: &str = r#"{"state":"running"}"#;
const LAST_WORD: &str = "end";

#[derive(Clone, Serialize)]
pub struct SentPart {
    pub path: String,
    pub commit: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SentCheck {
    pub id: String,
    pub kind: String,
    pub held_for_seconds: u64,
    pub organization: String,
    pub repository: String,
    pub command: Vec<String>,
    pub parts: Vec<SentPart>,
    pub bundle: Option<String>,
    pub ends_after_seconds: u64,
}

#[derive(Deserialize)]
struct Told {
    state: String,
    #[serde(default)]
    output: String,
}

#[derive(Clone)]
pub enum Answer {
    Whole(Vec<u8>),
    WithTheStateThatItWasTold,
}

#[derive(Clone, Debug)]
pub struct Said {
    pub at: Instant,
    pub line: String,
    pub text: String,
}

pub struct ServerOfChecks {
    address: SocketAddr,
    thread: Option<JoinHandle<()>>,
    heard: Receiver<Said>,
}

struct Answers {
    to_asks: Vec<Answer>,
    to_words: Vec<Answer>,
}

fn with_the_state(state: &str) -> Vec<u8> {
    answer(
        200,
        &format!(r#"{{"check":{{"id":"{C}","state":"{state}"}}}}"#),
    )
}

impl SentCheck {
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
}

impl Answer {
    pub fn of(status: u16, body: &str) -> Self {
        Self::Whole(answer(status, body))
    }

    pub fn with_the_work(text: &str) -> Self {
        Self::of(200, &format!(r#"{{"work":{text}}}"#))
    }

    pub fn with(check: &SentCheck) -> Self {
        Self::with_the_work(&check.text())
    }

    pub fn without_a_check() -> Self {
        Self::with_the_work("null")
    }

    pub fn with_retry_after(seconds: u32) -> Self {
        Self::Whole(answer_with(
            &format!("Retry-After: {seconds}\r\n"),
            200,
            r#"{"work":null}"#,
        ))
    }

    pub fn with_the_state(state: &str) -> Self {
        Self::Whole(with_the_state(state))
    }

    pub const fn none() -> Self {
        Self::Whole(Vec::new())
    }

    fn bytes_for(self, said: &Said) -> Vec<u8> {
        match self {
            Self::Whole(bytes) => bytes,
            Self::WithTheStateThatItWasTold => with_the_state(&said.state().unwrap()),
        }
    }
}

impl Said {
    fn of(request: Request) -> Self {
        Self {
            at: Instant::now(),
            line: request.line.strip_suffix(" HTTP/1.1").unwrap().to_owned(),
            text: request.body,
        }
    }

    pub fn asks_for_a_check(&self) -> bool {
        self.line == "POST /holds" && self.text.starts_with(r#"{"kinds":["check"],"#)
    }

    fn told(&self) -> Option<Told> {
        serde_json::from_str(&self.text).ok()
    }

    pub fn state(&self) -> Option<String> {
        self.told().map(|told| told.state)
    }

    pub fn output(&self) -> String {
        self.told().unwrap().output
    }

    pub fn tells_an_end(&self) -> bool {
        self.state().is_some_and(|state| state != "running")
    }
}

impl Answers {
    fn next_to(&mut self, said: &Said) -> Answer {
        if said.line == "POST /holds" {
            self.to_asks.pop().unwrap_or_else(Answer::without_a_check)
        } else {
            self.to_words
                .pop()
                .unwrap_or(Answer::WithTheStateThatItWasTold)
        }
    }

    fn answer_on(&mut self, mut stream: TcpStream, heard: &Sender<Said>) -> bool {
        let mut start = [0; LAST_WORD.len()];
        if stream.peek(&mut start).is_ok() && start == *LAST_WORD.as_bytes() {
            return false;
        }
        if let Some(request) = Request::from(&mut stream) {
            let said = Said::of(request);
            let bytes = self.next_to(&said).bytes_for(&said);
            heard.send(said).unwrap();
            assert!(stream.write_all(&bytes).is_ok(), "the run was gone");
        }
        true
    }
}

impl ServerOfChecks {
    pub fn that_answers(mut to_asks: Vec<Answer>, mut to_words: Vec<Answer>) -> Self {
        to_asks.reverse();
        to_words.reverse();
        let mut answers = Answers { to_asks, to_words };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (sender, heard) = channel();
        let thread =
            thread::spawn(
                move || {
                    while answers.answer_on(listener.accept().unwrap().0, &sender) {}
                },
            );
        Self {
            address,
            thread: Some(thread),
            heard,
        }
    }

    pub fn with(checks: &[SentCheck]) -> Self {
        Self::that_answers(checks.iter().map(Answer::with).collect(), Vec::new())
    }

    pub fn address(&self) -> String {
        format!("http://{}", self.address)
    }

    pub fn next(&self) -> Said {
        self.heard.recv_timeout(LONGEST_WAIT).unwrap()
    }

    fn next_that(&self, is_meant: impl Fn(&Said) -> bool) -> Said {
        loop {
            let said = self.next();
            if is_meant(&said) {
                return said;
            }
        }
    }

    pub fn next_ask(&self) -> Said {
        self.next_that(Said::asks_for_a_check)
    }

    pub fn next_end(&self) -> Said {
        self.next_that(Said::tells_an_end)
    }

    pub fn heard_until_now(&self) -> Vec<Said> {
        self.heard.try_iter().collect()
    }

    pub fn texts_heard_until_now(&self) -> Vec<String> {
        self.heard.try_iter().map(|said| said.text).collect()
    }

    pub fn asks_heard_until_now(&self) -> usize {
        self.heard.try_iter().filter(Said::asks_for_a_check).count()
    }

    pub fn heard_within(&self, time: Duration) -> Vec<Said> {
        thread::sleep(time);
        self.heard_until_now()
    }
}

impl Drop for ServerOfChecks {
    fn drop(&mut self) {
        if let Ok(mut stream) = TcpStream::connect(self.address) {
            stream.write_all(LAST_WORD.as_bytes()).unwrap();
        }
        self.thread.take().map(JoinHandle::join);
    }
}
