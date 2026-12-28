#![cfg(test)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use std::vec::IntoIter;

use rustls::{ServerConfig, ServerConnection, StreamOwned};

const END: &[u8; 3] = b"end";

#[derive(Clone)]
pub enum Then {
    Close,
    Wait,
    OneByteEachSecond(Vec<u8>),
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
}

fn is_the_end(stream: &TcpStream) -> bool {
    let mut start = [0; END.len()];
    stream.peek(&mut start).is_ok() && start == *END
}

fn request_answered_on(
    mut stream: impl Read + Write,
    replies: &mut IntoIter<Reply>,
) -> Option<Request> {
    let request = Request::from(&mut stream)?;
    if let Some(reply) = replies.next() {
        reply.send(&mut stream);
    }
    Some(request)
}

fn serve(listener: &TcpListener, replies: Vec<Reply>, tls: Option<&ServerConfig>) -> Seen {
    let mut replies = replies.into_iter();
    let mut seen = Seen::default();
    loop {
        let (stream, _) = listener.accept().unwrap();
        if is_the_end(&stream) {
            return seen;
        }
        seen.connections += 1;
        seen.requests.extend(match tls {
            None => request_answered_on(stream, &mut replies),
            Some(config) => {
                let connection = ServerConnection::new(config.clone().into()).unwrap();
                request_answered_on(StreamOwned::new(connection, stream), &mut replies)
            }
        });
    }
}

impl TestServer {
    fn start(replies: Vec<Reply>, tls: Option<ServerConfig>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        Self {
            address: listener.local_addr().unwrap(),
            thread: thread::spawn(move || serve(&listener, replies, tls.as_ref())),
        }
    }

    pub fn with(replies: Vec<Reply>) -> Self {
        Self::start(replies, None)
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
