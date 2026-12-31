use std::ffi::OsString;
use std::fmt;
use std::path::Path;

use crate::conversation::{self, Conversation};
use crate::identifier::Identifier;
use crate::name_of_a_work::{self, NameOfAWork};
use crate::one_line::in_one_line;
use crate::own_folder::OwnFolder;
use crate::printed_work::{
    Entry, Groups, HELD_BY_NO_SESSION, HELD_BY_THIS_SESSION, names_of, option_that_names,
    option_that_names_the_person, told_of,
};
use crate::record_of_works::{
    self, Act, Answer, Command, FirstPart, Given, Holder, Outcome, Place, Refusal, Work,
    works_told_to,
};
use crate::requests::{self, LONGEST_WAIT, Server};
use crate::session_of_a_command::{self, session_that_runs_it};
use crate::tell::{self, server_of_this_computer};
use crate::terminal_of_a_session::Told;

const COMPLETED: &str = "Completed:";
const REQUEST_NOT_HELD: &str = "The record does not hold the request as this command gave it.";
const NO_ORGANIZATION_OR_ONE: &str = "`--organization` or `--without-organization`";

#[derive(Debug)]
pub struct Order {
    pub act: Act,
    pub word: String,
    pub given: Given,
}

#[derive(Debug)]
pub enum Unsent {
    Name(name_of_a_work::Failure),
    Session(session_of_a_command::Failure),
    Server(tell::Unsent),
    Conversation(conversation::Failure),
    WordsNotFound(NameOfAWork),
}

#[derive(Debug)]
pub enum Failure {
    NothingSent(Unsent),
    Refused(Box<Command>, Refusal),
    NotKnown(Box<Command>, record_of_works::Failure),
    RestRefused(Box<Command>, FirstPart, Refusal),
    RestNotKnown(Box<Command>, FirstPart, record_of_works::Failure),
    WorksNotRead(requests::Failure),
    PlacesNotRead(Vec<Place>),
}

pub struct List {
    pub groups: String,
    pub end: Result<(), Failure>,
}

pub struct Written {
    pub text: String,
    pub told_to_the_terminal: Option<Told>,
}

impl fmt::Display for Unsent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(cause) => cause.fmt(formatter),
            Self::Session(cause @ session_of_a_command::Failure::NoSession) => write!(
                formatter,
                "This command runs in no session of Claude Code. {cause}"
            ),
            Self::Session(cause) => cause.fmt(formatter),
            Self::Server(cause) => cause.fmt(formatter),
            Self::Conversation(cause) => cause.fmt(formatter),
            Self::WordsNotFound(name) => write!(
                formatter,
                "No message that a person wrote in this session holds the words of --said. Give them as the person wrote them. A person can ask in this session to take over {}, by that name.",
                name.text()
            ),
        }
    }
}

fn holder_after(words: &str, holder: Option<&Holder>) -> String {
    holder.map_or_else(String::new, |holder| format!("{words}{}", told_of(holder)))
}

fn options_for(places: &[Place]) -> Vec<String> {
    places.iter().filter_map(option_that_names).collect()
}

fn options_after(words: &str, options: &[String]) -> String {
    if options.is_empty() {
        String::new()
    } else {
        format!("{words}{}", options.join(" or "))
    }
}

fn unknown_organization(place: &Place) -> String {
    match place {
        Place::Of(organization) => format!(
            "The server knows no such organization of this person: {}.",
            in_one_line(organization)
        ),
        Place::WithoutAnOrganization | Place::NotSaid => format!(
            "The server knows no such organization of this person as the one that it uses when none is named. {NO_ORGANIZATION_OR_ONE} names another place."
        ),
    }
}

fn unknown_person(person: Option<&str>) -> String {
    let person = person.map_or_else(String::new, |person| format!(": {}", in_one_line(person)));
    format!(
        "The server knows no such person in the place that this command goes to{person}. {NO_ORGANIZATION_OR_ONE} names another place."
    )
}

fn ambiguous_person(person: Option<&str>, persons: &[String]) -> String {
    let options: Vec<_> = persons
        .iter()
        .map(|person| option_that_names_the_person(person))
        .collect();
    format!(
        "{} names more than one person there. `--for` takes a text that names one{}.",
        person.map_or_else(|| "The text".to_owned(), in_one_line),
        options_after(": ", &options)
    )
}

const fn what_else_the_record_does_not_take(given: &Given) -> &'static str {
    if given.person.is_some() {
        " The text of `--for` can be white space alone too."
    } else {
        ""
    }
}

#[must_use]
pub fn held_by_another_session(holder: Option<&Holder>) -> String {
    format!(
        "Another session holds the work{}. This session does not hold it.",
        holder_after(", ", holder)
    )
}

const fn how_the_work_is_taken_over(command: &Command) -> &'static str {
    match command.act {
        Act::Claim if command.given.said.is_some() => {
            " The server did not take it over for the words of --said."
        }
        Act::Claim => {
            " When a person asked in this session to take it over, by the name of the work, `--said` takes it over with these words."
        }
        Act::Start
        | Act::Open
        | Act::Request
        | Act::Tick
        | Act::Untick
        | Act::Note
        | Act::Release
        | Act::Complete => "",
    }
}

pub fn why_it_was_refused(command: &Command, refusal: &Refusal) -> String {
    match refusal {
        Refusal::Exists(holder) => format!(
            "A work of this name is there{}. `hivemind work claim` takes one that nobody holds.",
            holder_after(", held by the session ", holder.as_deref())
        ),
        Refusal::HeldByAnotherSession(holder) => format!(
            "{}{}",
            held_by_another_session(holder.as_deref()),
            how_the_work_is_taken_over(command)
        ),
        Refusal::NameNotSaid => format!(
            "Another session holds the work, and the words of --said do not hold its name. A person asks for it in this session by the name {}.",
            command.name.text()
        ),
        Refusal::NotTheHolder(holder) => held_by_another_session(holder.as_deref()),
        Refusal::HeldByNoSession => {
            "No session holds the work. `hivemind work claim` takes it.".to_owned()
        }
        Refusal::Done => "The work is done.".to_owned(),
        Refusal::Missing => format!(
            "No work of this name was found. `hivemind work start` begins one. `hivemind work list` shows of which organization a work is, and {NO_ORGANIZATION_OR_ONE} names it."
        ),
        Refusal::RequestNotTaken => format!(
            "The record does not take this request: the request or a part is white space alone, one part stands twice, or the work would have parts without a request.{}",
            what_else_the_record_does_not_take(&command.given)
        ),
        Refusal::NoSuchPart => format!(
            "The work has no part with {}. `hivemind work list` shows the parts with their numbers.",
            command.given.number_of_a_part.map_or_else(
                || "this number".to_owned(),
                |number| format!("the number {number}")
            )
        ),
        Refusal::BranchOfAnotherWork(work) => format!(
            "Another work has the branch{}.",
            work.as_ref()
                .map_or_else(String::new, |work| format!(", {}", in_one_line(work)))
        ),
        Refusal::HandedOver => {
            let session = command.session.at_the_server().text();
            format!(
                "The work was handed over to this session. `hivemind work complete {session}` or `hivemind work fail {session}` ends it."
            )
        }
        Refusal::UnknownOrganization => unknown_organization(&command.given.place),
        Refusal::AmbiguousOrganization(organizations) => format!(
            "More than one organization of this person has this name. `--organization` takes the identifier of one{}.",
            options_after(": ", &options_for(organizations))
        ),
        Refusal::HeldInSeveralPlaces(places) => format!(
            "This session holds a work of this name in more than one place. {NO_ORGANIZATION_OR_ONE} has to name one{}.",
            options_after(": ", &options_for(places))
        ),
        Refusal::SessionOfAnotherComputer => {
            "The record ties this session to another computer.".to_owned()
        }
        Refusal::UnknownPerson => unknown_person(command.given.person.as_deref()),
        Refusal::AmbiguousPerson(persons) => {
            ambiguous_person(command.given.person.as_deref(), persons)
        }
        Refusal::ForAnotherReason(word) => format!("The server refused it with the word {word}."),
    }
}

fn what_was_written(command: &Command, part: FirstPart) -> String {
    let part = match part {
        FirstPart::TheBranch => "the branch",
        FirstPart::WhatComesNext => "what comes next",
    };
    format!(
        "This command wrote {part} for the work {}",
        command.name.text()
    )
}

const fn what_was_not_done_after(part: FirstPart) -> &'static str {
    match part {
        FirstPart::TheBranch => "not the rest of the note",
        FirstPart::WhatComesNext => "did not give the work back",
    }
}

const fn what_is_not_known_after(part: FirstPart) -> &'static str {
    match part {
        FirstPart::TheBranch => {
            "whether the rest of the note was written, and this session is not to count on it"
        }
        FirstPart::WhatComesNext => {
            "whether this session still holds the work, and it is not to count on it"
        }
    }
}

fn how_it_goes_on(command: &Command) -> String {
    format!(
        "hivemind keeps nothing of `hivemind work {} {}` for later. The command can be run again with the same words, and `hivemind work list` shows who holds the work.",
        command.act.word(),
        command.name.text()
    )
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NothingSent(cause) => write!(formatter, "Nothing was sent. {cause}"),
            Self::Refused(command, refusal) => write!(
                formatter,
                "This command wrote nothing for the work {}. {}",
                command.name.text(),
                why_it_was_refused(command, refusal)
            ),
            Self::NotKnown(command, cause) => write!(
                formatter,
                "{} It is not known whether the record was written, and this session is not to count on it. {}",
                in_one_line(&cause.to_string()),
                how_it_goes_on(command)
            ),
            Self::RestRefused(command, part, refusal) => write!(
                formatter,
                "{}, and {}. {} The command can be run again with the same words.",
                what_was_written(command, *part),
                what_was_not_done_after(*part),
                why_it_was_refused(command, refusal)
            ),
            Self::RestNotKnown(command, part, cause) => write!(
                formatter,
                "{} {} before that. It is not known {}. {}",
                in_one_line(&cause.to_string()),
                what_was_written(command, *part),
                what_is_not_known_after(*part),
                how_it_goes_on(command)
            ),
            Self::WorksNotRead(cause) => write!(
                formatter,
                "{} The works were not read, so it is not known which this session holds.",
                in_one_line(&cause.to_string())
            ),
            Self::PlacesNotRead(places) => write!(
                formatter,
                "The server could not read each place. The works of these are missing from the list: {}. It is not known who holds them, this session among them.",
                names_of(places)
            ),
        }
    }
}

const fn how_a_work_is_after(act: Act) -> &'static str {
    match act {
        Act::Start | Act::Claim | Act::Request | Act::Tick | Act::Untick | Act::Note => {
            HELD_BY_THIS_SESSION
        }
        Act::Open | Act::Release => HELD_BY_NO_SESSION,
        Act::Complete => COMPLETED,
    }
}

fn told_after(act: Act, work: &Work) -> Option<Told> {
    match act {
        Act::Start | Act::Claim | Act::Request | Act::Tick | Act::Untick | Act::Note => {
            Some(Told::of(work))
        }
        Act::Release | Act::Complete => Some(Told::of_no_work()),
        Act::Open => None,
    }
}

fn command_for_the_place(words: &str, place: &Place) -> String {
    option_that_names(place).map_or_else(
        || format!("`hivemind work {words}`"),
        |option| format!("`hivemind work {words} {option}`"),
    )
}

fn line_on_the_parts_that_are_left(work: &Work) -> String {
    let left = work.parts.iter().filter(|part| !part.done).count();
    if left == 0 {
        return String::new();
    }
    format!(
        "{left} of {} parts are not done. What is left of them goes on as a work of another name, which {} writes down, with the words that asked for it as its `--request`.\n",
        work.parts.len(),
        command_for_the_place(Act::Open.word(), &work.place)
    )
}

fn line_under_the_entry(command: &Command, work: &Work) -> String {
    let holds_the_request = command.given.has_its_request_in(work);
    match command.act {
        Act::Start if !holds_the_request => {
            format!("{REQUEST_NOT_HELD} `hivemind work request` writes it.\n")
        }
        Act::Open if !holds_the_request => format!(
            "{REQUEST_NOT_HELD} A session that holds the work writes it: {}, and then `hivemind work request`.\n",
            command_for_the_place("claim", &work.place)
        ),
        Act::Complete => line_on_the_parts_that_are_left(work),
        Act::Start
        | Act::Open
        | Act::Claim
        | Act::Request
        | Act::Tick
        | Act::Untick
        | Act::Note
        | Act::Release => String::new(),
    }
}

fn line_on_a_work_that_the_session_does_not_hold(command: &Command) -> String {
    let place = match &command.given.place {
        Place::NotSaid => String::new(),
        Place::WithoutAnOrganization => " without an organization".to_owned(),
        Place::Of(organization) => format!(" of the organization {}", in_one_line(organization)),
    };
    format!(
        "This session does not hold the work {}{place}.\n",
        command.name.text()
    )
}

const fn unsent_for_the_session(cause: session_of_a_command::Failure) -> Failure {
    Failure::NothingSent(Unsent::Session(cause))
}

fn session_that_asks(
    own: &OwnFolder,
    variable: impl Fn(&str) -> Option<OsString>,
) -> Result<Option<Identifier>, Failure> {
    match session_that_runs_it(own, variable) {
        Ok(session) => Ok(Some(session.at_the_server().clone())),
        Err(session_of_a_command::Failure::NoSession) => Ok(None),
        Err(cause) => Err(unsent_for_the_session(cause)),
    }
}

pub fn server_of(own: &OwnFolder) -> Result<Server, Failure> {
    server_of_this_computer(own).map_err(|cause| Failure::NothingSent(Unsent::Server(cause)))
}

pub fn list(own: &OwnFolder, variable: impl Fn(&str) -> Option<OsString>) -> Result<List, Failure> {
    let session = session_that_asks(own, variable)?;
    let mut works = works_told_to(session.as_ref(), &mut server_of(own)?, LONGEST_WAIT)
        .map_err(Failure::WorksNotRead)?;
    let not_read = works.not_read.take().unwrap_or_default();
    Ok(List {
        groups: Groups::of(works).text(&not_read),
        end: if not_read.is_empty() {
            Ok(())
        } else {
            Err(Failure::PlacesNotRead(not_read))
        },
    })
}

pub fn command_for(
    order: &Order,
    own: &OwnFolder,
    variable: impl Fn(&str) -> Option<OsString>,
) -> Result<Command, Failure> {
    Ok(Command {
        name: NameOfAWork::of(&order.word)
            .map_err(|cause| Failure::NothingSent(Unsent::Name(cause)))?,
        session: session_that_runs_it(own, variable).map_err(unsent_for_the_session)?,
        act: order.act,
        given: order.given.clone(),
    })
}

fn find_the_words_of(command: &Command, folder_of_claude_code: &Path) -> Result<(), Unsent> {
    let Some(words) = &command.given.said else {
        return Ok(());
    };
    let conversation = Conversation::of(&command.session.of_claude_code, folder_of_claude_code);
    if conversation.holds(words).map_err(Unsent::Conversation)? {
        Ok(())
    } else {
        Err(Unsent::WordsNotFound(command.name.clone()))
    }
}

pub fn give(
    command: Command,
    own: &OwnFolder,
    folder_of_claude_code: &Path,
) -> Result<Written, Failure> {
    let mut server = server_of(own)?;
    find_the_words_of(&command, folder_of_claude_code).map_err(Failure::NothingSent)?;
    let Outcome {
        written_before,
        answer,
    } = command.send_to(&mut server);
    match (answer, written_before) {
        (Ok(Answer::Done { work, person }), _) => {
            let entry = Entry::after_a_command(*work, person.as_deref());
            Ok(Written {
                text: format!(
                    "{}\n{}{}",
                    how_a_work_is_after(command.act),
                    entry.text(),
                    line_under_the_entry(&command, &entry.work)
                ),
                told_to_the_terminal: told_after(command.act, &entry.work)
                    .and_then(|told| told.unless_a_work_has(&command.session)),
            })
        }
        (Ok(Answer::NotHeldByTheSession), _) => Ok(Written {
            text: line_on_a_work_that_the_session_does_not_hold(&command),
            told_to_the_terminal: Told::of_no_work().unless_a_work_has(&command.session),
        }),
        (Ok(Answer::Refused(refusal)), None) => Err(Failure::Refused(Box::new(command), refusal)),
        (Ok(Answer::Refused(refusal)), Some(part)) => {
            Err(Failure::RestRefused(Box::new(command), part, refusal))
        }
        (Err(cause), None) => Err(Failure::NotKnown(Box::new(command), cause)),
        (Err(cause), Some(part)) => Err(Failure::RestNotKnown(Box::new(command), part, cause)),
    }
}
