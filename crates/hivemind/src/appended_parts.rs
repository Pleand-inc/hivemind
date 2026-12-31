use std::fmt;

use crate::command_on_the_record::{self, held_by_another_session, why_it_was_refused};
use crate::one_line::in_one_line;
use crate::printed_work::{
    Entry, HELD_BY_NO_SESSION, HELD_BY_THIS_SESSION, command_for_the_work, names_of,
    option_that_names,
};
use crate::record_of_works::{
    self, Act, Answer, Command, Given, Holder, ListedWork, Place, Refusal, Work, Works,
    works_told_to,
};
use crate::requests::{self, LONGEST_WAIT, Server};

const RUN_AGAIN: &str = "The command can be run again with the same words";
const HELD_BEFORE: &str =
    "This session held the work before, and this command did not give it back.";

#[derive(Debug)]
pub enum Undone {
    Refused(Box<Command>, Refusal),
    NotKnown(record_of_works::Failure),
}

#[derive(Debug)]
pub enum Parts {
    Written,
    ThereBefore,
    Undone(Undone),
}

#[derive(Debug)]
pub enum Hold {
    OfBefore,
    GivenBack,
    NotGivenBack(Undone),
}

#[derive(Debug)]
pub enum Failure {
    WorksNotRead(Box<Command>, requests::Failure),
    PlacesNotRead(Box<Command>, Vec<Place>),
    HeldInOtherPlaces(Box<Command>, Vec<Place>),
    HeldByAnotherSession(Box<Command>, Option<Box<Holder>>),
    ClaimRefused(command_on_the_record::Failure),
    NotKnownWhetherClaimed(Box<Command>, record_of_works::Failure),
    NotClaimedAgain(Box<Command>, record_of_works::Failure),
    DoneInPart(Box<Command>, Box<Parts>, Hold),
}

struct Appended {
    work: Work,
    there_before: Vec<u32>,
    parts: Parts,
}

fn nothing_written_for(request: &Command) -> String {
    format!(
        "This command wrote nothing for the work {}.",
        request.name.text()
    )
}

fn release_of(request: &Command) -> String {
    format!(
        "`{}`",
        command_for_the_work(Act::Release, request.name.text(), &request.given.place)
    )
}

fn options_for(places: &[Place]) -> String {
    let options: Vec<_> = places
        .iter()
        .filter_map(option_that_names)
        .map(|option| format!("`{option}`"))
        .collect();
    options.join(" and ")
}

fn sentence_on_the_parts(request: &Command, parts: &Parts) -> String {
    let name = request.name.text();
    match parts {
        Parts::Written => format!("This command wrote the parts into the work {name}."),
        Parts::ThereBefore => format!("The work {name} had the parts already."),
        Parts::Undone(Undone::Refused(command, refusal)) => format!(
            "This command wrote no part into the work {name}. {}",
            why_it_was_refused(command, refusal)
        ),
        Parts::Undone(Undone::NotKnown(cause)) => format!(
            "{} It is not known whether this command wrote the parts into the work {name}, and this session is not to count on it.",
            in_one_line(&cause.to_string())
        ),
    }
}

fn sentence_on_another_release(request: &Command, refusal: &Refusal) -> String {
    if matches!(
        refusal,
        Refusal::HandedOver | Refusal::SessionOfAnotherComputer
    ) {
        String::new()
    } else {
        format!("{} gives it back. ", release_of(request))
    }
}

fn sentence_on_the_hold(request: &Command, hold: &Hold) -> String {
    match hold {
        Hold::OfBefore => HELD_BEFORE.to_owned(),
        Hold::GivenBack => {
            "This session does not hold the work, because this command gave it back.".to_owned()
        }
        Hold::NotGivenBack(Undone::Refused(command, refusal)) => format!(
            "This command took the work and did not give it back. {} {}`hivemind work list` shows who holds it.",
            why_it_was_refused(command, refusal),
            sentence_on_another_release(request, refusal)
        ),
        Hold::NotGivenBack(Undone::NotKnown(cause)) => format!(
            "{} It is not known whether this session still holds the work. {} gives it back, and `hivemind work list` shows who holds it.",
            in_one_line(&cause.to_string()),
            release_of(request)
        ),
    }
}

fn sentence_on_another_run(parts: &Parts, hold: &Hold) -> String {
    let when = match (parts, hold) {
        (Parts::Written | Parts::ThereBefore | Parts::Undone(Undone::Refused(..)), _) => {
            return String::new();
        }
        (Parts::Undone(Undone::NotKnown(_)), Hold::OfBefore | Hold::GivenBack) => "",
        (Parts::Undone(Undone::NotKnown(_)), Hold::NotGivenBack(_)) => " after the release",
    };
    format!(" {RUN_AGAIN}{when}, which writes no part twice.")
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WorksNotRead(request, cause) => write!(
                formatter,
                "{} The works were not read, so it is not known whether this session holds the work. {} {RUN_AGAIN}.",
                in_one_line(&cause.to_string()),
                nothing_written_for(request)
            ),
            Self::PlacesNotRead(request, places) => write!(
                formatter,
                "{} The server could not read each place. The works of these are missing from the list: {}. It is not known whether this session holds the work. {RUN_AGAIN}.",
                nothing_written_for(request),
                names_of(places)
            ),
            Self::HeldInOtherPlaces(request, places) => write!(
                formatter,
                "{} This session holds a work of this name, which {} names. It is not known whether {} names the same organization.",
                nothing_written_for(request),
                options_for(places),
                options_for(std::slice::from_ref(&request.given.place))
            ),
            Self::HeldByAnotherSession(request, holder) => write!(
                formatter,
                "{} {} The command can be run again when no session holds the work, which `hivemind work list` shows.",
                nothing_written_for(request),
                held_by_another_session(holder.as_deref())
            ),
            Self::ClaimRefused(cause) => cause.fmt(formatter),
            Self::NotKnownWhetherClaimed(request, cause) => write!(
                formatter,
                "{} {} It is not known whether this session holds the work now, and this session is not to count on it. {} gives it back, and the command can be run again after that. `hivemind work list` shows who holds the work.",
                in_one_line(&cause.to_string()),
                nothing_written_for(request),
                release_of(request)
            ),
            Self::NotClaimedAgain(request, cause) => write!(
                formatter,
                "{} {} {HELD_BEFORE} {RUN_AGAIN}.",
                in_one_line(&cause.to_string()),
                nothing_written_for(request)
            ),
            Self::DoneInPart(request, parts, hold) => write!(
                formatter,
                "{} {}{}",
                sentence_on_the_parts(request, parts),
                sentence_on_the_hold(request, hold),
                sentence_on_another_run(parts, hold)
            ),
        }
    }
}

fn place_of_the_held_work(request: &Command, works: Works) -> Result<Option<Place>, Failure> {
    let has_the_name = |listed: &&ListedWork| listed.work.name.text() == request.name.text();
    let place_of = |listed: &ListedWork| listed.work.place.clone();
    let held: Vec<_> = works
        .yours
        .iter()
        .filter(has_the_name)
        .map(place_of)
        .collect();
    let not_held: Vec<_> = works
        .others
        .iter()
        .map(|held| &held.listed)
        .chain(works.free.iter().map(|free| &free.listed))
        .filter(has_the_name)
        .map(place_of)
        .collect();
    let not_read = works.not_read.unwrap_or_default();
    let named = &request.given.place;
    if *named == Place::NotSaid {
        return match (held.as_slice(), not_read.is_empty()) {
            ([_, _, ..], _) => Err(Failure::ClaimRefused(
                command_on_the_record::Failure::Refused(
                    Box::new(request.clone()),
                    Refusal::HeldInSeveralPlaces(held),
                ),
            )),
            ([] | [_], false) => Err(Failure::PlacesNotRead(Box::new(request.clone()), not_read)),
            ([], true) => Ok(None),
            ([place], true) => Ok(Some(place.clone())),
        };
    }
    let is_among = |places: &[Place]| places.iter().any(|place| named.is_answered_with(place));
    let could_be_named =
        |place: &Place| matches!(place, Place::Of(_)) && matches!(named, Place::Of(_));
    if is_among(&held) {
        Ok(Some(named.clone()))
    } else if is_among(&not_held) {
        Ok(None)
    } else if !not_read.is_empty() {
        Err(Failure::PlacesNotRead(Box::new(request.clone()), not_read))
    } else if held.iter().any(could_be_named) {
        Err(Failure::HeldInOtherPlaces(
            Box::new(request.clone()),
            held.into_iter().filter(could_be_named).collect(),
        ))
    } else {
        Ok(None)
    }
}

fn work_after(command: Command, server: &mut Server) -> Result<Work, Undone> {
    match command.send_to(server).answer {
        Ok(Answer::Done { work, .. }) => Ok(*work),
        Ok(Answer::NotHeldByTheSession) => {
            Err(Undone::NotKnown(record_of_works::Failure::OfAnotherCommand))
        }
        Ok(Answer::Refused(refusal)) => Err(Undone::Refused(Box::new(command), refusal)),
        Err(cause) => Err(Undone::NotKnown(cause)),
    }
}

fn hold_after_the_release(release: Command, server: &mut Server) -> Hold {
    match release.send_to(server).answer {
        Ok(Answer::NotHeldByTheSession) => Hold::GivenBack,
        Ok(Answer::Done { .. }) => {
            Hold::NotGivenBack(Undone::NotKnown(record_of_works::Failure::OfAnotherCommand))
        }
        Ok(Answer::Refused(refusal)) => {
            Hold::NotGivenBack(Undone::Refused(Box::new(release), refusal))
        }
        Err(cause) => Hold::NotGivenBack(Undone::NotKnown(cause)),
    }
}

fn appended_to(claimed: Work, request: &Command, server: &mut Server) -> Appended {
    let there_before: Vec<_> = claimed
        .numbered_parts()
        .filter(|(_, part)| request.given.parts.contains(&part.text))
        .map(|(number, _)| number)
        .collect();
    let mut texts: Vec<_> = claimed.parts.iter().map(|part| part.text.clone()).collect();
    let new: Vec<_> = request
        .given
        .parts
        .iter()
        .filter(|part| !texts.contains(part))
        .cloned()
        .collect();
    if new.is_empty() {
        return Appended {
            work: claimed,
            there_before,
            parts: Parts::ThereBefore,
        };
    }
    texts.extend(new);
    let whole_list = Command {
        given: Given {
            parts: texts,
            ..request.given.clone()
        },
        ..request.clone()
    };
    match work_after(whole_list, server) {
        Ok(work) => Appended {
            work,
            there_before,
            parts: Parts::Written,
        },
        Err(cause) => Appended {
            work: claimed,
            there_before,
            parts: Parts::Undone(cause),
        },
    }
}

fn line_on_the_parts_that_were_there(numbers: &[u32]) -> String {
    if numbers.is_empty() {
        return String::new();
    }
    let parts: Vec<_> = numbers
        .iter()
        .map(|number| format!("part {number}"))
        .collect();
    format!(
        "The work had these of the given parts already, and this command did not write them again: {}.\n",
        parts.join(", ")
    )
}

fn on_the_same_work(request: &Command, act: Act) -> Command {
    Command {
        act,
        given: Given {
            place: request.given.place.clone(),
            ..Given::default()
        },
        ..request.clone()
    }
}

fn claimed(request: &Command, was_held: bool, server: &mut Server) -> Result<Work, Failure> {
    work_after(on_the_same_work(request, Act::Claim), server).map_err(|cause| match cause {
        Undone::Refused(_, Refusal::HeldByAnotherSession(holder)) => {
            Failure::HeldByAnotherSession(Box::new(request.clone()), holder)
        }
        Undone::Refused(claim, refusal) => {
            Failure::ClaimRefused(command_on_the_record::Failure::Refused(claim, refusal))
        }
        Undone::NotKnown(cause) if was_held => {
            Failure::NotClaimedAgain(Box::new(request.clone()), cause)
        }
        Undone::NotKnown(cause) => {
            Failure::NotKnownWhetherClaimed(Box::new(request.clone()), cause)
        }
    })
}

pub fn append(order: Command, server: &mut Server) -> Result<String, Failure> {
    let works = match works_told_to(Some(order.session.at_the_server()), server, LONGEST_WAIT) {
        Ok(works) => works,
        Err(cause) => return Err(Failure::WorksNotRead(Box::new(order), cause)),
    };
    let held_in = place_of_the_held_work(&order, works)?;
    let was_held = held_in.is_some();
    let request = Command {
        given: Given {
            place: held_in.unwrap_or_else(|| order.given.place.clone()),
            ..order.given.clone()
        },
        ..order
    };
    let work = claimed(&request, was_held, server)?;
    let appended = appended_to(work, &request, server);
    let hold = if was_held {
        Hold::OfBefore
    } else {
        hold_after_the_release(on_the_same_work(&request, Act::Release), server)
    };
    let how_the_work_is = match (&appended.parts, &hold) {
        (Parts::Written | Parts::ThereBefore, Hold::OfBefore) => HELD_BY_THIS_SESSION,
        (Parts::Written | Parts::ThereBefore, Hold::GivenBack) => HELD_BY_NO_SESSION,
        (Parts::Undone(_), _) | (_, Hold::NotGivenBack(_)) => {
            return Err(Failure::DoneInPart(
                Box::new(request),
                Box::new(appended.parts),
                hold,
            ));
        }
    };
    Ok(format!(
        "{how_the_work_is}\n{}{}",
        Entry::after_a_command(appended.work, None).text(),
        line_on_the_parts_that_were_there(&appended.there_before)
    ))
}
