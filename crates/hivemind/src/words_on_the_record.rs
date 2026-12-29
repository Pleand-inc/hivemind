use clap::builder::{NonEmptyStringValueParser, ValueParser};
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command, value_parser};

use crate::command_on_the_record::Order;
use crate::record_of_works::{Act, Given, NotedBranch, Place};

const NAME: &str = "name";
const WHAT: &str = "what";
const PROGRESS: &str = "progress";
const WAITS: &str = "waits";
const NEXT: &str = "next";
const BRANCH: &str = "branch";
const PULL_REQUEST: &str = "pr";
const ORGANISATION: &str = "organisation";
const WITHOUT_ORGANISATION: &str = "without-organisation";
const VALUES_OF_A_NOTE: &str = "values";
const NAME_AND_WHAT: &str = "<name> --what <text>";
const NAME_AND_VALUES_OF_A_NOTE: &str = "<name> {--progress <text> | --waits <text> | --next <text> | --branch <repository>:<branch> [--pr <number>]}...";

fn name(help: &'static str) -> Arg {
    Arg::new(NAME)
        .help(help)
        .required(true)
        .value_parser(ValueParser::string())
}

fn option(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name)
        .long(name)
        .help(help)
        .allow_hyphen_values(true)
        .value_name("text")
        .value_parser(ValueParser::string())
}

fn what() -> Arg {
    option(WHAT, "What the work is, for those who see the list")
        .required(true)
        .value_parser(NonEmptyStringValueParser::new())
}

fn branch_in(text: &str) -> Result<NotedBranch, &'static str> {
    text.split_once(':')
        .filter(|(repository, name)| !repository.is_empty() && !name.is_empty())
        .map(|(repository, name)| NotedBranch {
            repository: repository.to_owned(),
            name: name.to_owned(),
            pull_request: None,
        })
        .ok_or("a branch is written as <repository>:<branch>")
}

fn branch() -> Arg {
    option(BRANCH, "A branch of the work")
        .value_name("repository>:<branch")
        .value_parser(branch_in)
}

fn pull_request() -> Arg {
    option(PULL_REQUEST, "The number of the pull request of the branch")
        .value_name("number")
        .value_parser(value_parser!(u32).range(1..))
        .requires(BRANCH)
}

fn organisation() -> Arg {
    option(
        ORGANISATION,
        "The organisation that the work is of, by its name or by the identifier that the server has for it",
    )
    .value_name(ORGANISATION)
    .value_parser(NonEmptyStringValueParser::new())
}

fn without_organisation() -> Arg {
    Arg::new(WITHOUT_ORGANISATION)
        .long(WITHOUT_ORGANISATION)
        .help("Say that the work is of no organisation")
        .action(ArgAction::SetTrue)
        .conflicts_with(ORGANISATION)
}

fn usage_of(act: Act, words: &str) -> String {
    format!(
        "hivemind work {} {words} [--organisation <organisation> | --without-organisation]",
        act.word()
    )
}

fn command_on_a_name(act: Act, words: &str, about: &'static str) -> Command {
    Command::new(act.word())
        .about(about)
        .override_usage(usage_of(act, words))
        .arg(name(
            "The name of the work: lower-case letters, digits and hyphens",
        ))
}

fn with_a_place(command: Command) -> Command {
    command.arg(organisation()).arg(without_organisation())
}

#[must_use]
pub fn complete() -> Command {
    let usage = format!(
        "{}\n       hivemind work complete <identifier>",
        usage_of(Act::Complete, "<name>")
    );
    with_a_place(
        Command::new(Act::Complete.word())
            .about("End a work as done")
            .override_usage(usage)
            .arg(name(
                "The name of the work, or the identifier of one that was handed over",
            )),
    )
}

#[must_use]
pub fn commands_that_take_a_name_alone() -> [Command; 5] {
    [
        command_on_a_name(
            Act::Start,
            NAME_AND_WHAT,
            "Begin a work that this session holds, for others to see",
        )
        .arg(what()),
        command_on_a_name(
            Act::Open,
            NAME_AND_WHAT,
            "Write a work down that another session is to do",
        )
        .arg(what()),
        command_on_a_name(
            Act::Claim,
            "<name>",
            "Have this session hold a work that nobody holds",
        ),
        command_on_a_name(
            Act::Note,
            NAME_AND_VALUES_OF_A_NOTE,
            "Write how a work stands that this session holds, with one or more of --progress, --waits, --next and --branch",
        )
        .arg(option(PROGRESS, "How far the work is"))
        .arg(option(WAITS, "What the work waits for"))
        .arg(option(NEXT, "What comes next"))
        .arg(branch())
        .arg(pull_request())
        .group(
            ArgGroup::new(VALUES_OF_A_NOTE)
                .args([PROGRESS, WAITS, NEXT, BRANCH])
                .multiple(true)
                .required(true),
        ),
        command_on_a_name(
            Act::Release,
            "<name> [--next <text>]",
            "Give a work back that this session holds",
        )
        .arg(option(NEXT, "What the next session goes on with")),
    ]
    .map(with_a_place)
}

fn place_in(words: &ArgMatches) -> Place {
    if words.get_flag(WITHOUT_ORGANISATION) {
        Place::WithoutAnOrganisation
    } else {
        words
            .get_one::<String>(ORGANISATION)
            .cloned()
            .map_or(Place::NotSaid, Place::Of)
    }
}

fn branch_noted_in(words: &ArgMatches) -> Option<NotedBranch> {
    words
        .try_get_one::<NotedBranch>(BRANCH)
        .unwrap_or_default()
        .map(|branch| NotedBranch {
            pull_request: words.get_one::<u32>(PULL_REQUEST).copied(),
            ..branch.clone()
        })
}

#[must_use]
pub fn order_in(act: Act, words: &ArgMatches) -> Option<Order> {
    let value = |name| {
        words
            .try_get_one::<String>(name)
            .unwrap_or_default()
            .cloned()
    };
    Some(Order {
        act,
        word: value(NAME)?,
        given: Given {
            what: value(WHAT),
            progress: value(PROGRESS),
            waits: value(WAITS),
            next: value(NEXT),
            branch: branch_noted_in(words),
            place: place_in(words),
        },
    })
}
