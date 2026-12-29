use std::ffi::OsStr;
use std::fmt;
use std::io;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::thread;
use std::time::{Duration, Instant};

use hivemind_rules::pause_with_the_server;

use crate::address::Address;
use crate::decision::Decision;
use crate::event_of_a_hook::{self, Event};
use crate::kept_questions::{self, QuestionOfThisHook, QuestionsOfAWork, State};
use crate::key::{self, Key};
use crate::own_folder::OwnFolder;
use crate::process::Process;
use crate::record;
use crate::requests::{
    self, AnswerToAQuestion, Asked, QuestionOfAWork, ReceptionOfAQuestion, Server,
};
use crate::settings;

const TIME_BETWEEN_LOOKS: Duration = Duration::from_secs(1);
const SECONDS_BETWEEN_REQUESTS: u64 = 5;

#[derive(Debug)]
pub enum Failure {
    Event(event_of_a_hook::Failure),
    Work(record::Failure),
    NotKept(kept_questions::Failure),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Event(cause) => cause.fmt(formatter),
            Self::Work(cause) => cause.fmt(formatter),
            Self::NotKept(cause) => cause.fmt(formatter),
        }
    }
}

enum Stop {
    Ended,
    NotPrinted(io::Error),
}

struct Contact {
    address: Address,
    key: Key,
    answers: bool,
}

struct Reply<T> {
    heard: Option<T>,
    pause: Duration,
}

struct ServerThatMayAnswer {
    address: Address,
    cut: bool,
    pause: Duration,
}

pub struct Question {
    own: OwnFolder,
    id: QuestionOfAWork,
    kept: QuestionOfThisHook,
    asked: Option<Asked>,
}

pub struct OpenQuestion {
    question: Question,
    session: Process,
}

#[must_use]
pub fn pause_after(seconds_named_by_the_server: Option<u64>) -> Duration {
    Duration::from_secs(
        seconds_named_by_the_server.map_or(SECONDS_BETWEEN_REQUESTS, |named| {
            pause_with_the_server(SECONDS_BETWEEN_REQUESTS, named, false)
        }),
    )
}

impl Question {
    pub fn in_the_work_called(name: &OsStr, event: Event, own: OwnFolder) -> Result<Self, Failure> {
        let work = record::called(&own, name).map_err(Failure::Work)?.id;
        let kept = QuestionsOfAWork::on_this_computer(&own, &work)
            .open_one_with(event.digest().map_err(Failure::Event)?)
            .map_err(Failure::NotKept)?;
        Ok(Self {
            id: QuestionOfAWork {
                work,
                question: kept.id.clone(),
            },
            own,
            kept,
            asked: event.asked(),
        })
    }

    #[must_use]
    pub const fn in_the_session(self, session: Process) -> OpenQuestion {
        OpenQuestion {
            question: self,
            session,
        }
    }

    fn contact(&self) -> Option<Contact> {
        let Ok(settings) = settings::of_this_computer(&self.own) else {
            return None;
        };
        let Ok(key) = key::of_this_computer(&self.own) else {
            return None;
        };
        Some(Contact {
            address: settings.server,
            key,
            answers: settings.answers,
        })
    }

    fn contact_to_ask(&self, server: &ServerThatMayAnswer) -> Option<Contact> {
        self.contact()
            .filter(|contact| contact.answers && contact.address == server.address)
    }

    fn decision_on(&self, answer: Decision, server: &ServerThatMayAnswer) -> Option<Decision> {
        self.contact_to_ask(server)?;
        answer.on_the_answer(server.cut, self.kept.is_open())
    }

    fn hand_over(
        &self,
        decision: Decision,
        print: impl Fn(&str) -> io::Result<()>,
    ) -> Result<(), Stop> {
        print(decision.output()).map_err(Stop::NotPrinted)?;
        let state = match decision {
            Decision::Allow => State::Allowed,
            Decision::Deny => State::Denied,
        };
        match self.kept.end_as(state) {
            Ok(()) | Err(_) => Ok(()),
        }
    }
}

impl OpenQuestion {
    fn look(&self) -> Result<(), Stop> {
        if self.session.is_there() && self.question.kept.is_open() {
            Ok(())
        } else {
            Err(Stop::Ended)
        }
    }

    fn wait(&self, pause: Duration) -> Result<(), Stop> {
        let over = Instant::now() + pause;
        loop {
            self.look()?;
            let left = over.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(());
            }
            thread::sleep(left.min(TIME_BETWEEN_LOOKS));
        }
    }

    fn reply_to<T: Send + 'static>(
        &self,
        contact: Contact,
        request: impl FnOnce(&mut Server) -> Result<T, requests::Failure> + Send + 'static,
    ) -> Result<Reply<T>, Stop> {
        let (replied, reply) = channel();
        let started = thread::Builder::new().spawn(move || {
            let mut server = Server::at(contact.address, contact.key);
            replied.send(Reply {
                heard: request(&mut server).ok(),
                pause: pause_after(server.seconds_of_the_pause_named_last()),
            })
        });
        match started {
            Ok(_) | Err(_) => {}
        }
        loop {
            match reply.recv_timeout(TIME_BETWEEN_LOOKS) {
                Ok(reply) => return Ok(reply),
                Err(RecvTimeoutError::Timeout) => self.look()?,
                Err(RecvTimeoutError::Disconnected) => {
                    return Ok(Reply {
                        heard: None,
                        pause: pause_after(None),
                    });
                }
            }
        }
    }

    fn tell(&self, mut asked: Option<Asked>) -> Result<Option<ServerThatMayAnswer>, Stop> {
        loop {
            let Some(contact) = self.question.contact() else {
                self.wait(TIME_BETWEEN_LOOKS)?;
                continue;
            };
            asked = asked.filter(|_| contact.answers);
            let address = contact.address.clone();
            let id = self.question.id.clone();
            let sent = asked.clone();
            let reply = self.reply_to(contact, move |server| server.tell_a_question(&id, sent))?;
            match reply.heard {
                Some(ReceptionOfAQuestion::Taken) => {
                    return Ok(asked.map(|asked| ServerThatMayAnswer {
                        address,
                        cut: asked.cut,
                        pause: reply.pause,
                    }));
                }
                Some(ReceptionOfAQuestion::Refused) => return Err(Stop::Ended),
                None => self.wait(reply.pause)?,
            }
        }
    }

    fn take_the_answer_of(
        &self,
        server: &ServerThatMayAnswer,
        print: impl Fn(&str) -> io::Result<()>,
    ) -> Result<(), Stop> {
        let mut pause = server.pause;
        loop {
            self.wait(pause)?;
            let Some(contact) = self.question.contact_to_ask(server) else {
                pause = TIME_BETWEEN_LOOKS;
                continue;
            };
            let id = self.question.id.clone();
            let reply = self.reply_to(contact, move |server| server.answer_to_a_question(&id))?;
            pause = reply.pause;
            match reply.heard {
                Some(AnswerToAQuestion::Given(answer)) => {
                    let handed_over = self.question.kept.while_no_other_changes_it(|| {
                        self.question
                            .decision_on(answer, server)
                            .map(|decision| self.question.hand_over(decision, &print))
                    });
                    if let Some(handed_over) = handed_over {
                        return handed_over;
                    }
                }
                Some(AnswerToAQuestion::QuestionEnded) => return Err(Stop::Ended),
                Some(AnswerToAQuestion::NotYet) | None => {}
            }
        }
    }

    fn wait_for_its_end(&self) -> Result<(), Stop> {
        loop {
            self.wait(TIME_BETWEEN_LOOKS)?;
        }
    }

    pub fn put_to_the_web(mut self, print: impl Fn(&str) -> io::Result<()>) -> io::Result<()> {
        let asked = self.question.asked.take();
        let end = self.tell(asked).and_then(|server| match server {
            Some(server) => self.take_the_answer_of(&server, print),
            None => self.wait_for_its_end(),
        });
        match end {
            Ok(()) | Err(Stop::Ended) => Ok(()),
            Err(Stop::NotPrinted(cause)) => Err(cause),
        }
    }
}
