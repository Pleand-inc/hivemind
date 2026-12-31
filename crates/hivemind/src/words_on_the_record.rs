use clap::builder::{NonEmptyStringValueParser, ValueParser};
use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command, value_parser};

use crate::command_on_the_record::Order;
use crate::record_of_works::{Act, Given, NotedBranch, Place};

const EARLIER_WORD_OF_ADD: &str = "open";
const NAME: &str = "name";
const WHAT: &str = "what";
const PROGRESS: &str = "progress";
const WAITS: &str = "waits";
const NEXT: &str = "next";
const BRANCH: &str = "branch";
const PULL_REQUEST: &str = "pr";
const ORGANIZATION: &str = "organization";
const WITHOUT_ORGANIZATION: &str = "without-organization";
const SAID: &str = "said";
const REQUEST: &str = "request";
const PART: &str = "part";
const PERSON: &str = "for";
const NUMBER_OF_A_PART: &str = "number";
const VALUES: &str = "values";
const NAME_AND_NUMBER_OF_A_PART: &str = "<name> <number>";
const NAME_AND_VALUES_OF_A_REQUEST: &str = "<name> {--request <text> | --part <text>}...";
const NAME_WHAT_AND_REQUEST: &str = "<name> --what <text> [--request <text> [--part <text>]...]";
const NAME_WHAT_REQUEST_AND_PERSON: &str =
    "<name> --what <text> [--request <text> [--part <text>]...] [--for <person>]";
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

fn request() -> Arg {
    option(
        REQUEST,
        "What a person asked for with the work, in the words of the person",
    )
    .value_parser(NonEmptyStringValueParser::new())
}

fn part() -> Arg {
    option(
        PART,
        "One thing that the request asks for. The option can stand several times",
    )
    .value_parser(NonEmptyStringValueParser::new())
    .action(ArgAction::Append)
}

fn person() -> Arg {
    option(
        PERSON,
        "The person that the work is for, by a text by which the server knows the person. The sessions of the person are told of the work at their start",
    )
    .value_name("person")
    .value_parser(NonEmptyStringValueParser::new())
}

fn said() -> Arg {
    option(
        SAID,
        "The words in which a person asked in this session to take the work over, by its name, as the person wrote them",
    )
    .value_parser(NonEmptyStringValueParser::new())
}

fn number_of_a_part() -> Arg {
    Arg::new(NUMBER_OF_A_PART)
        .help("The number of the part, as the entry of the work shows it")
        .required(true)
        .value_parser(value_parser!(u32).range(1..))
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

fn organization() -> Arg {
    option(
        ORGANIZATION,
        "The organization that the work is of, by its name or by the identifier that the server has for it",
    )
    .value_name(ORGANIZATION)
    .value_parser(NonEmptyStringValueParser::new())
}

fn without_organization() -> Arg {
    Arg::new(WITHOUT_ORGANIZATION)
        .long(WITHOUT_ORGANIZATION)
        .help("Say that the work is of no organization")
        .action(ArgAction::SetTrue)
        .conflicts_with(ORGANIZATION)
}

fn usage_of(command: &str, words: &str) -> String {
    format!(
        "hivemind work {command} {words} [--organization <organization> | --without-organization]"
    )
}

fn command_named(command: &'static str, words: &str, about: &'static str) -> Command {
    Command::new(command)
        .about(about)
        .override_usage(usage_of(command, words))
        .arg(name(
            "The name of the work: lower-case letters, digits and hyphens",
        ))
}

fn command_on_a_name(act: Act, words: &str, about: &'static str) -> Command {
    command_named(act.word(), words, about)
}

fn with_a_place(command: Command) -> Command {
    command.arg(organization()).arg(without_organization())
}

#[must_use]
pub fn complete() -> Command {
    let usage = format!(
        "{}\n       hivemind work complete <identifier>",
        usage_of(Act::Complete.word(), "<name>")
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

fn one_or_more_of<const COUNT: usize>(options: [&'static str; COUNT]) -> ArgGroup {
    ArgGroup::new(VALUES)
        .args(options)
        .multiple(true)
        .required(true)
}

fn command_that_writes_a_new_work(act: Act, words: &str, about: &'static str) -> Command {
    command_on_a_name(act, words, about)
        .arg(what())
        .arg(request())
        .arg(part().requires(REQUEST))
}

fn command_that_marks_a_part(act: Act, about: &'static str) -> Command {
    command_on_a_name(act, NAME_AND_NUMBER_OF_A_PART, about).arg(number_of_a_part())
}

fn text_of_a_new_part_in(text: &str) -> Result<String, &'static str> {
    if text.trim().is_empty() {
        Err("a part is more than white space")
    } else {
        Ok(text.to_owned())
    }
}

fn command_that_appends() -> Command {
    command_named(
        "append",
        "<name> --part <text>...",
        "Write one or more parts behind those that a work has, of a work that nobody holds or that this session holds, and leave each other value and its holder as they are",
    )
    .arg(part().value_parser(text_of_a_new_part_in).required(true))
}

#[must_use]
pub fn commands_that_take_a_name_alone() -> [Command; 9] {
    [
        command_that_writes_a_new_work(
            Act::Start,
            NAME_WHAT_AND_REQUEST,
            "Begin a work that this session holds, for others to see",
        ),
        command_that_writes_a_new_work(
            Act::Open,
            NAME_WHAT_REQUEST_AND_PERSON,
            "Write a work down that another session is to do, and with --for one for the person that this names",
        )
        .arg(person())
        .alias(EARLIER_WORD_OF_ADD),
        command_on_a_name(
            Act::Claim,
            "<name> [--said <text>]",
            "Have this session hold a work that nobody holds, and with --said also one that another session holds",
        )
        .arg(said()),
        command_on_a_name(
            Act::Request,
            NAME_AND_VALUES_OF_A_REQUEST,
            "Write what a person asked for with a work that this session holds, with --request, one or more --part, or both, in place of what the work has",
        )
        .arg(request())
        .arg(part())
        .group(one_or_more_of([REQUEST, PART])),
        command_that_appends(),
        command_that_marks_a_part(
            Act::Tick,
            "Mark a part of the request as done, of a work that this session holds",
        ),
        command_that_marks_a_part(
            Act::Untick,
            "Mark a part of the request as not done, of a work that this session holds",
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
        .group(one_or_more_of([PROGRESS, WAITS, NEXT, BRANCH])),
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
    if words.get_flag(WITHOUT_ORGANIZATION) {
        Place::WithoutAnOrganization
    } else {
        words
            .get_one::<String>(ORGANIZATION)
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

fn parts_in(words: &ArgMatches) -> Vec<String> {
    words
        .try_get_many::<String>(PART)
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .cloned()
        .collect()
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
            said: value(SAID),
            request: value(REQUEST),
            parts: parts_in(words),
            person: value(PERSON),
            number_of_a_part: words
                .try_get_one::<u32>(NUMBER_OF_A_PART)
                .unwrap_or_default()
                .copied(),
            progress: value(PROGRESS),
            waits: value(WAITS),
            next: value(NEXT),
            branch: branch_noted_in(words),
            place: place_in(words),
        },
    })
}
