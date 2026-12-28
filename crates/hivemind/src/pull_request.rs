use std::fmt;

use http::uri::Authority;
use serde::{Deserialize, Serialize};

use crate::address::is_a_host_and_a_port;

const LONGEST: usize = 2000;
const NAMES_OF_THE_NETWORK_AROUND: [&str; 2] = ["local", "localhost"];
const MARKS_IN_A_PATH: &[u8] = b"-._~!$&'()*+,;=:@";

#[derive(Debug)]
pub struct AnotherForm;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(try_from = "String")]
pub struct PullRequest(String);

impl fmt::Display for AnotherForm {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The address of a pull request is https://<host>/<path>/<number>. Its host is a name with a dot, it has no user, no query and no fragment, and it has at most {LONGEST} characters."
        )
    }
}

fn names_a_host_that_others_reach(host: &str) -> bool {
    host.rsplit_once('.').is_some_and(|(_, last)| {
        !host.starts_with('[')
            && host.split('.').all(|part| !part.is_empty())
            && !last.bytes().all(|byte| byte.is_ascii_digit())
            && !NAMES_OF_THE_NETWORK_AROUND
                .iter()
                .any(|name| last.eq_ignore_ascii_case(name))
    })
}

fn stands_for_itself(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || MARKS_IN_A_PATH.contains(&byte)
}

fn starts_with_the_code_of_a_byte(after_a_percent_sign: &str) -> bool {
    after_a_percent_sign
        .split_at_checked(2)
        .is_some_and(|(code, rest)| {
            code.bytes().all(|byte| byte.is_ascii_hexdigit()) && rest.bytes().all(stands_for_itself)
        })
}

fn is_a_part_of_a_path(part: &str) -> bool {
    let mut pieces = part.split('%');
    !part.is_empty()
        && pieces
            .next()
            .is_some_and(|start| start.bytes().all(stands_for_itself))
        && pieces.all(starts_with_the_code_of_a_byte)
}

fn is_a_number(part: &str) -> bool {
    !part.is_empty() && !part.starts_with('0') && part.bytes().all(|byte| byte.is_ascii_digit())
}

fn parts_of(address: &str) -> Option<(Authority, &str, &str)> {
    let (authority, path) = address.strip_prefix("https://")?.split_once('/')?;
    let (path, number) = path.rsplit_once('/')?;
    Some((authority.parse().ok()?, path, number))
}

fn is_of_the_form(address: &str) -> bool {
    address.len() <= LONGEST
        && parts_of(address).is_some_and(|(authority, path, number)| {
            is_a_host_and_a_port(&authority)
                && names_a_host_that_others_reach(authority.host())
                && path.split('/').all(is_a_part_of_a_path)
                && is_a_number(number)
        })
}

impl TryFrom<String> for PullRequest {
    type Error = AnotherForm;

    fn try_from(address: String) -> Result<Self, AnotherForm> {
        if is_of_the_form(&address) {
            Ok(Self(address))
        } else {
            Err(AnotherForm)
        }
    }
}

impl PullRequest {
    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}
