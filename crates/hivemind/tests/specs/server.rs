#![cfg(test)]

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::iter;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use std::vec::IntoIter;

use rustls::{ServerConfig, ServerConnection, StreamOwned};

use crate::processes::{LONGEST_WAIT, wait_for, wait_until};
use crate::session_on_the_record::EMPTY_LIST;
use crate::work::{
    ANOTHER_WORK, ANSWER_WITH_W, ANSWER_WITHOUT_A_WORK, THIRD_WORK, W, answer_with_the_work,
};

const END: &[u8; 3] = b"end";

#[derive(Clone)]
pub enum Then {
    Close,
    Wait,
    OneByteEachSecond(Vec<u8>),
    After(Duration, Vec<u8>),
    OnceThereIs(PathBuf, Vec<u8>),
    SayWhenTheClientCloses(Sender<Instant>),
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

#[derive(Default)]
pub struct Replies {
    pub to_heartbeats: Vec<Reply>,
    pub to_others: Vec<Reply>,
}

#[derive(Clone, Debug)]
pub struct Arrival {
    pub at: Instant,
    pub said: String,
}

pub struct TestServer {
    address: SocketAddr,
    thread: JoinHandle<Seen>,
    arrivals: Receiver<Arrival>,
    works: Sender<Reply>,
    lists: Sender<Reply>,
    signs: Sender<Reply>,
    answers: Sender<AnswerToOneQuestion>,
    ends: Sender<RepliesToEnds>,
}

struct AnswerToOneQuestion {
    question: String,
    reply: Reply,
}

struct RepliesToEnds {
    question: String,
    replies: IntoIter<Reply>,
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

pub fn heartbeat_of(work: &str) -> String {
    format!("POST /works/{work}/heartbeats {{}}")
}

pub fn told_the_end_of_the_session_of(work: &str) -> String {
    told_of(work, r#"{"step":"session-ended"}"#)
}

pub fn asked_for_the_answer_to(question: &str) -> String {
    format!("GET /works/{W}/questions/{question} ")
}

pub fn told_the_end_of_the_question(question: &str, answer: &str) -> String {
    format!(r#"PATCH /works/{W}/questions/{question} {{"state":"ended","answer":{answer}}}"#)
}

fn read_until_the_client_closes(stream: &mut impl Read) {
    while stream.read(&mut [0; 64]).is_ok_and(|count| count > 0) {}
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

    pub fn with_retry_after(value: &str, status: u16, body: &str) -> Self {
        Self::whole(answer_with(
            &format!("Retry-After: {value}\r\n"),
            status,
            body,
        ))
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

    pub fn with_the_answer(answer: &str) -> Self {
        Self::with_retry_after("1", 200, &format!(r#"{{"answer":{answer}}}"#))
    }

    pub fn that_has_the_question() -> Self {
        Self::with_retry_after("1", 204, "")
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
            Then::Wait => read_until_the_client_closes(stream),
            Then::SayWhenTheClientCloses(closed) => {
                read_until_the_client_closes(stream);
                closed.send(Instant::now()).unwrap();
            }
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
    pub fn from(stream: &mut impl Read) -> Option<Self> {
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

fn listener_at(address: &str) -> TcpListener {
    TcpListener::bind(address).unwrap()
}

enum Afterwards {
    Closes,
    GivesTheWorksThatItGets,
}

struct Manner {
    replies: Replies,
    afterwards: Afterwards,
}

impl From<Replies> for Manner {
    fn from(replies: Replies) -> Self {
        Self {
            replies,
            afterwards: Afterwards::Closes,
        }
    }
}

impl From<Vec<Reply>> for Replies {
    fn from(to_others: Vec<Reply>) -> Self {
        Self {
            to_heartbeats: Vec::new(),
            to_others,
        }
    }
}

struct Desk {
    to_heartbeats: IntoIter<Reply>,
    to_others: IntoIter<Reply>,
    arrived: Sender<Arrival>,
    works: Receiver<Reply>,
    lists: Receiver<Reply>,
    list_that_it_got_last: Option<Reply>,
    signs: Receiver<Reply>,
    answer_to_each_sign: Option<Reply>,
    answers: Receiver<AnswerToOneQuestion>,
    answers_that_it_got: Vec<AnswerToOneQuestion>,
    ends: Receiver<RepliesToEnds>,
    ends_that_it_got: Vec<RepliesToEnds>,
    afterwards: Afterwards,
}

impl Desk {
    fn reply_for_the_end_in(&mut self, arrival: &Arrival) -> Option<Reply> {
        self.ends_that_it_got.extend(self.ends.try_iter());
        self.ends_that_it_got
            .iter_mut()
            .filter(|ends| {
                arrival.tells_the_end_of_a_question() && arrival.said.contains(&ends.question)
            })
            .find_map(|ends| ends.replies.next())
    }

    fn reply_with_a_list(&mut self) -> Option<Reply> {
        if let Some(list) = self.lists.try_iter().last() {
            self.list_that_it_got_last = Some(list);
        }
        let without_one = match self.afterwards {
            Afterwards::Closes => None,
            Afterwards::GivesTheWorksThatItGets => Some(Reply::of(200, EMPTY_LIST)),
        };
        self.list_that_it_got_last.clone().or(without_one)
    }

    fn reply_to_each_sign(&mut self) -> Option<Reply> {
        if let Some(answer) = self.signs.try_iter().last() {
            self.answer_to_each_sign = Some(answer);
        }
        self.answer_to_each_sign.clone()
    }

    fn reply_with_the_answer_for(&mut self, arrival: &Arrival) -> Reply {
        self.answers_that_it_got.extend(self.answers.try_iter());
        self.answers_that_it_got
            .iter()
            .rev()
            .find(|answer| arrival.said.contains(&answer.question))
            .map_or_else(
                || Reply::with_the_answer("null"),
                |answer| answer.reply.clone(),
            )
    }

    fn reply_while_it_goes_on(&mut self, arrival: &Arrival) -> Reply {
        if arrival.said == ASKED_FOR_A_WORK {
            self.works
                .try_recv()
                .unwrap_or_else(|_| Reply::without_a_work())
        } else if arrival.asks_for_an_answer() {
            self.reply_with_the_answer_for(arrival)
        } else if arrival.tells_a_question() {
            Reply::that_has_the_question()
        } else {
            Reply::taken()
        }
    }

    fn reply_afterwards_to(&mut self, arrival: &Arrival) -> Reply {
        match self.afterwards {
            Afterwards::Closes => Reply::closed(),
            Afterwards::GivesTheWorksThatItGets => self.reply_while_it_goes_on(arrival),
        }
    }

    fn request_and_reply_on(&mut self, stream: &mut impl Read) -> Option<(Request, Reply)> {
        let request = Request::from(stream)?;
        let arrival = Arrival {
            at: Instant::now(),
            said: request.said(),
        };
        let reply = if arrival.is_a_heartbeat() {
            self.to_heartbeats.next().unwrap_or_else(Reply::taken)
        } else {
            let list = arrival
                .asks_for_the_works()
                .then(|| self.reply_with_a_list())
                .flatten();
            let to_a_sign = arrival
                .is_a_sign()
                .then(|| self.reply_to_each_sign())
                .flatten();
            list.or(to_a_sign)
                .or_else(|| self.reply_for_the_end_in(&arrival))
                .or_else(|| self.to_others.next())
                .unwrap_or_else(|| self.reply_afterwards_to(&arrival))
        };
        self.arrived.send(arrival).unwrap();
        Some((request, reply))
    }
}

fn opened_again(listener: TcpListener) -> TcpListener {
    let address = listener.local_addr().unwrap();
    drop(listener);
    wait_for("the port that no starting process holds", || {
        TcpListener::bind(address).ok()
    })
}

fn next_connection_at(mut listener: TcpListener) -> (TcpStream, TcpListener) {
    loop {
        match listener.accept() {
            Ok((stream, _)) => return (stream, listener),
            Err(cause) => {
                assert_eq!(cause.kind(), ErrorKind::ConnectionAborted, "{cause}");
                listener = opened_again(listener);
            }
        }
    }
}

fn serve(mut listener: TcpListener, mut desk: Desk, tls: Option<&ServerConfig>) -> Seen {
    let mut seen = Seen::default();
    thread::scope(|scope| {
        loop {
            let mut stream;
            (stream, listener) = next_connection_at(listener);
            if is_the_end(&stream) {
                return;
            }
            seen.connections += 1;
            if let Some(config) = tls {
                let connection = ServerConnection::new(config.clone().into()).unwrap();
                let mut stream = StreamOwned::new(connection, stream);
                if let Some((request, reply)) = desk.request_and_reply_on(&mut stream) {
                    seen.requests.push(request);
                    scope.spawn(move || reply.send(&mut stream));
                }
            } else if let Some((request, reply)) = desk.request_and_reply_on(&mut stream) {
                seen.requests.push(request);
                scope.spawn(move || reply.send(&mut stream));
            }
        }
    });
    seen
}

impl Arrival {
    pub fn is_a_heartbeat(&self) -> bool {
        self.said.contains("/heartbeats")
    }

    pub fn is_a_sign(&self) -> bool {
        self.said.starts_with("PATCH /sessions/")
            && self.said.contains(r#" {"state":"#)
            && !self.said.contains(r#""left""#)
    }

    pub fn asks_for_the_works(&self) -> bool {
        self.said.starts_with("GET ") && self.said.contains("/works?session=")
    }

    pub fn asks_for_an_answer(&self) -> bool {
        self.said.starts_with("GET /works/")
    }

    pub fn tells_a_question(&self) -> bool {
        self.said.starts_with("PUT /works/") && self.said.contains("/questions/")
    }

    pub fn tells_the_end_of_a_question(&self) -> bool {
        self.said.starts_with("PATCH ") && self.said.contains("/questions/")
    }
}

impl TestServer {
    fn start(listener: TcpListener, manner: impl Into<Manner>, tls: Option<ServerConfig>) -> Self {
        let Manner {
            replies,
            afterwards,
        } = manner.into();
        let (arrived, arrivals) = channel();
        let (works, works_that_it_gets) = channel();
        let (lists, lists_that_it_gets) = channel();
        let (signs, answers_to_signs) = channel();
        let (answers, answers_that_it_gets) = channel();
        let (ends, ends_that_it_gets) = channel();
        let desk = Desk {
            to_heartbeats: replies.to_heartbeats.into_iter(),
            to_others: replies.to_others.into_iter(),
            arrived,
            works: works_that_it_gets,
            lists: lists_that_it_gets,
            list_that_it_got_last: None,
            signs: answers_to_signs,
            answer_to_each_sign: None,
            answers: answers_that_it_gets,
            answers_that_it_got: Vec::new(),
            ends: ends_that_it_gets,
            ends_that_it_got: Vec::new(),
            afterwards,
        };
        Self {
            address: listener.local_addr().unwrap(),
            thread: thread::spawn(move || serve(listener, desk, tls.as_ref())),
            arrivals,
            works,
            lists,
            signs,
            answers,
            ends,
        }
    }

    fn at_the_address_that_goes_on_after(replies: Replies, address: &str) -> Self {
        let manner = Manner {
            replies,
            afterwards: Afterwards::GivesTheWorksThatItGets,
        };
        Self::start(listener_at(address), manner, None)
    }

    pub fn that_goes_on_after(replies: impl Into<Replies>) -> Self {
        Self::at_the_address_that_goes_on_after(replies.into(), "127.0.0.1:0")
    }

    pub fn that_goes_on_at(address: &str) -> Self {
        Self::at_the_address_that_goes_on_after(Replies::default(), address)
    }

    pub fn gets(&self, work: Reply) {
        self.works.send(work).unwrap();
    }

    pub fn answers_each_list_with(&self, reply: Reply) {
        self.lists.send(reply).unwrap();
    }

    pub fn answers_each_sign_with(&self, reply: Reply) {
        self.signs.send(reply).unwrap();
    }

    pub fn answers_each_question_about(&self, question: &str, reply: Reply) {
        let answer = AnswerToOneQuestion {
            question: question.to_owned(),
            reply,
        };
        self.answers.send(answer).unwrap();
    }

    pub fn answers_the_ends_of(&self, question: &str, replies: Vec<Reply>) {
        let ends = RepliesToEnds {
            question: question.to_owned(),
            replies: replies.into_iter(),
        };
        self.ends.send(ends).unwrap();
    }

    pub fn web_says(&self, answer: &str, question: &str) {
        self.answers_each_question_about(question, Reply::with_the_answer(answer));
    }

    pub fn next(&self) -> Arrival {
        self.arrivals.recv_timeout(LONGEST_WAIT).unwrap()
    }

    pub fn next_arrival(&self) -> String {
        self.next().said
    }

    pub fn arrivals_since_the_last_look(&self) -> Vec<String> {
        self.arrivals
            .try_iter()
            .map(|arrival| arrival.said)
            .collect()
    }

    pub fn arrivals_within(&self, time: Duration) -> Vec<Arrival> {
        let end = Instant::now() + time;
        iter::from_fn(|| {
            self.arrivals
                .recv_timeout(end.saturating_duration_since(Instant::now()))
                .ok()
        })
        .collect()
    }

    fn arrivals_until_one(
        &self,
        longest: Duration,
        is_the_one: impl Fn(&Arrival) -> bool,
    ) -> Result<Vec<Arrival>, Vec<Arrival>> {
        let end = Instant::now() + longest;
        let mut arrivals = Vec::new();
        while !arrivals.last().is_some_and(&is_the_one) {
            let left = end.saturating_duration_since(Instant::now());
            let Ok(arrival) = self.arrivals.recv_timeout(left) else {
                return Err(arrivals);
            };
            arrivals.push(arrival);
        }
        Ok(arrivals)
    }

    pub fn arrivals_until(&self, said: &str, longest: Duration) -> Vec<Arrival> {
        self.arrivals_until_one(longest, |arrival| arrival.said == said)
            .unwrap_or_else(|others| {
                panic!("{said} did not come within {longest:?}, but {others:#?}")
            })
    }

    pub fn arrivals_until_the_end_of_a_question(&self, longest: Duration) -> Vec<Arrival> {
        self.arrivals_until_one(longest, Arrival::tells_the_end_of_a_question)
            .unwrap_or_else(|others| panic!("No end came within {longest:?}, but {others:#?}"))
    }

    pub fn with(replies: Vec<Reply>) -> Self {
        Self::that_answers(Replies {
            to_heartbeats: Vec::new(),
            to_others: replies,
        })
    }

    pub fn that_answers(replies: Replies) -> Self {
        Self::start(listener_at("127.0.0.1:0"), replies, None)
    }

    pub fn at(address: &str) -> Self {
        Self::start(listener_at(address), Replies::default(), None)
    }

    pub fn that_gives_w() -> Self {
        Self::with(vec![Reply::with_w(), Reply::taken()])
    }

    pub fn over_tls(replies: Vec<Reply>, config: ServerConfig) -> Self {
        let replies = Replies {
            to_heartbeats: Vec::new(),
            to_others: replies,
        };
        Self::start(listener_at("127.0.0.1:0"), replies, Some(config))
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
