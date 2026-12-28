#![cfg(test)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use std::vec::IntoIter;

use rustls::{ServerConfig, ServerConnection, StreamOwned};

use crate::processes::{LONGEST_WAIT, wait_until};
use crate::work::{
    ANOTHER_WORK, ANSWER_WITH_W, ANSWER_WITHOUT_A_WORK, THIRD_WORK, answer_with_the_work,
};

const END: &[u8; 3] = b"end";

#[derive(Clone)]
pub enum Then {
    Close,
    Wait,
    OneByteEachSecond(Vec<u8>),
    After(Duration, Vec<u8>),
    OnceThereIs(PathBuf, Vec<u8>),
}

#[derive(Clone)]
pub struct Reply {
    pub at_once: Vec<u8>,
    pub then: Then,
}

#[derive(Debug)]
pub struct Request {
    pub line: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

#[derive(Debug, Default)]
pub struct Seen {
    pub connections: usize,
    pub requests: Vec<Request>,
}

pub struct TestServer {
    address: SocketAddr,
    thread: JoinHandle<Seen>,
    arrivals: Receiver<String>,
}

pub const ASKED_FOR_A_WORK: &str = r#"POST /holds {"kinds":["session"]}"#;

fn told_of(work: &str, step: &str) -> String {
    format!("POST /works/{work}/steps {step}")
}

pub fn told_a_session_of(work: &str) -> String {
    told_of(work, r#"{"step":"session-started"}"#)
}

pub fn told_a_failed_start_of(work: &str, reason: &str) -> String {
    told_of(
        work,
        &format!(r#"{{"step":"start-failed","reason":"{reason}"}}"#),
    )
}

pub fn told_a_pull_request_of(work: &str, address: &str) -> String {
    told_of(
        work,
        &format!(r#"{{"step":"pull-request-opened","address":"{address}"}}"#),
    )
}

pub fn told_as_completed(work: &str) -> String {
    told_of(work, r#"{"step":"work-completed"}"#)
}

pub fn told_as_failed(work: &str) -> String {
    told_of(work, r#"{"step":"work-failed"}"#)
}

pub fn answer(status: u16, body: &str) -> Vec<u8> {
    answer_with("", status, body)
}

pub fn answer_with(headers: &str, status: u16, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status} Status\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

impl Reply {
    pub fn whole(answer: Vec<u8>) -> Self {
        Self {
            at_once: answer,
            then: Then::Close,
        }
    }

    pub fn of(status: u16, body: &str) -> Self {
        Self::whole(answer(status, body))
    }

    pub fn with_w() -> Self {
        Self::of(200, ANSWER_WITH_W)
    }

    pub fn with_another_work() -> Self {
        Self::of(200, &answer_with_the_work(ANOTHER_WORK))
    }

    pub fn with_a_third_work() -> Self {
        Self::of(200, &answer_with_the_work(THIRD_WORK))
    }

    pub fn without_a_work() -> Self {
        Self::of(200, ANSWER_WITHOUT_A_WORK)
    }

    pub fn taken() -> Self {
        Self::of(204, "")
    }

    pub fn taken_once_there_is(file: PathBuf) -> Self {
        Self {
            at_once: Vec::new(),
            then: Then::OnceThereIs(file, answer(204, "")),
        }
    }

    pub fn taken_after(pause: Duration) -> Self {
        Self {
            at_once: Vec::new(),
            then: Then::After(pause, answer(204, "")),
        }
    }

    pub fn closed() -> Self {
        Self::whole(Vec::new())
    }

    pub fn silence() -> Self {
        Self {
            at_once: Vec::new(),
            then: Then::Wait,
        }
    }

    fn send(self, stream: &mut (impl Read + Write)) {
        if stream.write_all(&self.at_once).is_err() || stream.flush().is_err() {
            return;
        }
        match self.then {
            Then::Close => {}
            Then::Wait => while stream.read(&mut [0; 64]).is_ok_and(|count| count > 0) {},
            Then::OneByteEachSecond(bytes) => {
                for byte in bytes {
                    if stream.write_all(&[byte]).is_err() || stream.flush().is_err() {
                        return;
                    }
                    thread::sleep(Duration::from_secs(1));
                }
            }
            Then::After(pause, bytes) => {
                thread::sleep(pause);
                assert!(stream.write_all(&bytes).is_ok(), "the run was gone");
            }
            Then::OnceThereIs(file, bytes) => {
                wait_until("the file for the answer", || file.exists());
                assert!(stream.write_all(&bytes).is_ok(), "the run was gone");
            }
        }
    }
}

impl Request {
    fn from(stream: &mut impl Read) -> Option<Self> {
        let mut reader = BufReader::new(stream);
        let mut head = Vec::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).ok()? == 0 {
                return None;
            }
            if line == "\r\n" {
                break;
            }
            head.push(line.trim_end().to_owned());
        }
        let mut request = Self {
            line: head.remove(0),
            headers: head
                .iter()
                .map(|header| {
                    let (name, value) = header.split_once(": ").unwrap();
                    (name.to_lowercase(), value.to_owned())
                })
                .collect(),
            body: String::new(),
        };
        let length = request
            .header("content-length")
            .map_or(0, |length| length.parse().unwrap());
        reader
            .take(length)
            .read_to_string(&mut request.body)
            .unwrap();
        Some(request)
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(other, _)| other == name)
            .map(|(_, value)| value.as_str())
    }

    fn said(&self) -> String {
        let line = self.line.strip_suffix(" HTTP/1.1").unwrap();
        format!("{line} {}", self.body)
    }
}

impl Seen {
    pub fn said(&self) -> Vec<String> {
        self.requests.iter().map(Request::said).collect()
    }
}

fn is_the_end(stream: &TcpStream) -> bool {
    let mut start = [0; END.len()];
    stream.peek(&mut start).is_ok() && start == *END
}

struct Desk {
    replies: IntoIter<Reply>,
    arrived: Sender<String>,
}

impl Desk {
    fn request_answered_on(&mut self, mut stream: impl Read + Write) -> Option<Request> {
        let request = Request::from(&mut stream)?;
        self.arrived.send(request.said()).unwrap();
        if let Some(reply) = self.replies.next() {
            reply.send(&mut stream);
        }
        Some(request)
    }
}

fn serve(listener: &TcpListener, mut desk: Desk, tls: Option<&ServerConfig>) -> Seen {
    let mut seen = Seen::default();
    loop {
        let (stream, _) = listener.accept().unwrap();
        if is_the_end(&stream) {
            return seen;
        }
        seen.connections += 1;
        seen.requests.extend(match tls {
            None => desk.request_answered_on(stream),
            Some(config) => {
                let connection = ServerConnection::new(config.clone().into()).unwrap();
                desk.request_answered_on(StreamOwned::new(connection, stream))
            }
        });
    }
}

impl TestServer {
    fn start(replies: Vec<Reply>, tls: Option<ServerConfig>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let (arrived, arrivals) = channel();
        let desk = Desk {
            replies: replies.into_iter(),
            arrived,
        };
        Self {
            address: listener.local_addr().unwrap(),
            thread: thread::spawn(move || serve(&listener, desk, tls.as_ref())),
            arrivals,
        }
    }

    pub fn next_arrival(&self) -> String {
        self.arrivals.recv_timeout(LONGEST_WAIT).unwrap()
    }

    pub fn arrivals_since_the_last_look(&self) -> Vec<String> {
        self.arrivals.try_iter().collect()
    }

    pub fn with(replies: Vec<Reply>) -> Self {
        Self::start(replies, None)
    }

    pub fn that_gives_w() -> Self {
        Self::with(vec![Reply::with_w(), Reply::taken()])
    }

    pub fn over_tls(replies: Vec<Reply>, config: ServerConfig) -> Self {
        Self::start(replies, Some(config))
    }

    pub fn address(&self) -> String {
        format!("http://{}", self.address)
    }

    pub fn address_over_tls(&self) -> String {
        format!("https://localhost:{}", self.address.port())
    }

    pub fn seen(self) -> Seen {
        TcpStream::connect(self.address)
            .unwrap()
            .write_all(END)
            .unwrap();
        self.thread.join().unwrap()
    }
}
