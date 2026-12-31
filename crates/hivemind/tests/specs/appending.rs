#![cfg(test)]

use crate::runs::Ran;
use crate::server::Reply;
use crate::session_on_the_record::{
    APPEND, Act, CLAIM, LEFT_IS_NOT_DONE_AND_RIGHT_IS, NAME, RELEASE, S, SessionOnTheRecord,
    claimed, given_back, line_of_a_failure, patched,
};

pub const THE_THREE_PARTS: &str = r#"{"parts":["Left","Right","Oil it"]}"#;
pub const OF_LIFTS: &str = r#","organization":"Lifts & Sons""#;
pub const OF_ACME: &str = r#","organization":"Acme""#;
pub const OF_NONE: &str = r#","organization":null"#;
pub const NOT_READ_IN_ACME: &str = r#","notRead":["Acme"]"#;

const CLAIM_OF_THE_TWO_PARTS: Act = Act {
    request: LEFT_IS_NOT_DONE_AND_RIGHT_IS,
    ..CLAIM
};

#[derive(Clone, Copy)]
pub struct Listed {
    pub yours: &'static [&'static str],
    pub others: &'static [&'static str],
    pub free: &'static [&'static str],
    pub beside: &'static str,
}

pub const FREE: Listed = Listed {
    yours: &[],
    others: &[],
    free: &[""],
    beside: "",
};
pub const HELD: Listed = Listed {
    yours: &[""],
    others: &[],
    free: &[],
    beside: "",
};

pub struct Appending {
    pub ran: Ran,
    pub said: Vec<String>,
}

fn entries(places: &[&str], beside: &str) -> String {
    let entries: Vec<_> = places
        .iter()
        .map(|place| {
            format!(r#"{{"name":"{NAME}"{LEFT_IS_NOT_DONE_AND_RIGHT_IS}{place}{beside}}}"#)
        })
        .collect();
    entries.join(",")
}

impl Listed {
    pub fn text(self) -> String {
        format!(
            r#"{{"yours":[{}],"others":[{}],"free":[{}]{}}}"#,
            entries(self.yours, ""),
            entries(self.others, r#","holder":{"session":"0a1b2c3d"}"#),
            entries(self.free, ""),
            self.beside
        )
    }

    pub fn reply(self) -> Reply {
        Reply::of(200, &self.text())
    }
}

pub fn claim_done(beside: &str) -> Reply {
    CLAIM_OF_THE_TWO_PARTS.done_with(beside)
}

pub fn done_after(list: Listed, place: &str) -> Vec<Reply> {
    vec![
        list.reply(),
        claim_done(place),
        APPEND.done_with(place),
        RELEASE.done(),
    ]
}

pub fn done_for(name: &str, session: &str) -> Vec<Reply> {
    vec![
        Reply::of(200, &FREE.text().replace(NAME, name)),
        CLAIM_OF_THE_TWO_PARTS.done_for(name, session),
        APPEND.done_for(name, session),
        RELEASE.done(),
    ]
}

pub fn the_list() -> String {
    format!("GET /works?session={S} ")
}

pub fn requests_for_a_held_work() -> [String; 3] {
    [the_list(), claimed("{}"), patched(THE_THREE_PARTS)]
}

pub fn requests_for_a_free_work() -> [String; 4] {
    let [list, claim, parts] = requests_for_a_held_work();
    [list, claim, parts, given_back()]
}

pub fn appends(replies: Vec<Reply>, words: &[String]) -> Appending {
    let session = SessionOnTheRecord::with(replies);
    let ran = session.runs(words);
    Appending {
        ran,
        said: session.said(),
    }
}

pub fn appends_oil_it(replies: Vec<Reply>) -> Appending {
    appends(replies, &APPEND.words())
}

impl Appending {
    pub fn line(&self) -> String {
        let line = line_of_a_failure(&self.ran);
        assert!(line.contains(NAME), "{line}");
        line
    }
}
