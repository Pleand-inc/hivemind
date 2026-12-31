use std::ffi::OsString;

use clap::builder::{StyledStr, ValueParser};
use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{Arg, ArgMatches, Error, value_parser};

use crate::check_on_another_computer;
use crate::command_on_the_record::Order;
use crate::identifier::Identifier;
use crate::name_of_a_work::NameOfAWork;
use crate::newest_commit::{Branch, Repository};
use crate::record_of_works::{Act, Place};
use crate::update::Version;
use crate::words_of_a_check;
use crate::words_on_the_record::{self, order_in};

const IDENTIFIER: &str = "identifier";
const ADDRESS: &str = "address";
const NUMBER: &str = "number";
const VERSION: &str = "version";
const UPDATE: &str = "update";
const REPOSITORY: &str = "repository";
const BRANCH: &str = "branch";

pub enum Command {
    BranchShow {
        repository: Repository,
        branch: Branch,
    },
    CheckRun(check_on_another_computer::Order),
    CheckTake,
    HookAdd,
    HookRemove,
    HookRun,
    HookShow,
    KeySet,
    QuestionAsk(OsString),
    QuestionSettle(OsString),
    SessionAccompany(u32),
    SessionList,
    SessionWatch(OsString),
    Update(Option<Version>),
    WorkAppend(Box<Order>),
    WorkComplete(OsString),
    WorkFail(OsString),
    WorkLink {
        work: OsString,
        address: OsString,
    },
    WorkList,
    WorkOnTheRecord(Box<Order>),
    WorkShow(OsString),
    WorkTake,
}

fn word(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name)
        .help(help)
        .required(true)
        .value_parser(ValueParser::os_string())
}

fn identifier() -> Arg {
    word(IDENTIFIER, "The identifier of the work")
}

fn group(name: &'static str) -> clap::Command {
    clap::Command::new(name)
        .subcommand_required(true)
        .arg_required_else_help(true)
}

fn commands_of_the_branches() -> clap::Command {
    group("branch")
        .about("The branches of which the server knows the newest commit")
        .subcommand(
            clap::Command::new("show")
                .about("Print the newest commit that the server knows of a branch")
                .arg(
                    Arg::new(REPOSITORY)
                        .value_name("owner>/<repository")
                        .help("The owner and the name of the repository, such as ada/engine")
                        .required(true)
                        .value_parser(|word: &str| {
                            Repository::of(word).ok_or("no owner and name of a repository")
                        }),
                )
                .arg(
                    Arg::new(BRANCH)
                        .help("The name of the branch, such as develop")
                        .required(true)
                        .value_parser(|word: &str| Branch::of(word).ok_or("no name of a branch")),
                ),
        )
}

fn commands_of_the_checks() -> clap::Command {
    group("check")
        .about("The checks that members of your organizations have other computers run")
        .subcommand(words_of_a_check::run())
        .subcommand(clap::Command::new("take").about(
            "Take one check of a repository that \"checks\" of the settings names, and run it in a closed place: without the network, and without your files",
        ))
}

fn command_of_the_update() -> clap::Command {
    clap::Command::new(UPDATE)
        .about("Install the newest release of hivemind, or the version that you name, also an older one. The version before stays on this computer")
        .override_usage("hivemind update [version]")
        .arg(
            Arg::new(VERSION)
                .help("Three numbers with dots between them, such as 0.5.0")
                .num_args(0..)
                .allow_hyphen_values(true)
                .value_parser(ValueParser::os_string()),
        )
}

fn commands() -> clap::Command {
    group("hivemind")
        .version(env!("CARGO_PKG_VERSION"))
        .about(env!("CARGO_PKG_DESCRIPTION"))
        .subcommand(commands_of_the_branches())
        .subcommand(commands_of_the_checks())
        .subcommand(command_of_the_update())
        .subcommand(
            group("hook")
                .about("The hook by which an open session of Claude Code has this computer take work, is told the works that it holds, and lets go of them when its person leaves it at the prompt")
                .subcommand(clap::Command::new("add").about(
                    "Put the hook into the settings of Claude Code, for the sessions that begin from now on",
                ))
                .subcommand(clap::Command::new("remove").about(
                    "Take the hook out of the settings of Claude Code, and have the open sessions take no more work",
                ))
                .subcommand(clap::Command::new("run").about(
                    "Have the session that begins take work, and tell it the works that it holds. Tell the server when the person leaves a session at its prompt, so that its works are let go of. Claude Code runs this command itself, and you have no need of it",
                ))
                .subcommand(clap::Command::new("show").about(
                    "Print whether this computer asks for work: the hook, the companions of the open sessions, and what the last round met. Print also what became of the last sign with which the server learns how the open sessions are, and whether the sessions of works tell the server when they ask for a permission",
                )),
        )
        .subcommand(
            group("key")
                .about("The key by which this computer speaks to the server")
                .subcommand(
                    clap::Command::new("set")
                        .about("Keep the key that is piped in, in the place of the one before"),
                ),
        )
        .subcommand(
            group("question")
                .about("The questions for a permission at which the session of a work waits")
                .subcommand(
                    clap::Command::new("ask")
                        .about("Tell the server that the session waits at a question, and take the answer that is given on the web. Claude Code runs this command itself, and you have no need of it")
                        .arg(identifier()),
                )
                .subcommand(
                    clap::Command::new("settle")
                        .about("Keep that the call of a question ran. Claude Code runs this command itself, and you have no need of it")
                        .arg(identifier()),
                ),
        )
        .subcommand(
            group("session")
                .about("The sessions that hivemind started on this computer")
                .subcommand(
                    clap::Command::new("accompany")
                        .about("Take work for as long as an open session lives, and tell the server whether that session works, asks something or waits, and when its process is gone. hivemind starts this command itself, and you have no need of it")
                        .arg(
                            Arg::new(NUMBER)
                                .help("The number of the process of the open session")
                                .required(true)
                                .value_parser(value_parser!(u32)),
                        ),
                )
                .subcommand(clap::Command::new("list").about(
                    "Print the sessions that live: the work, the process, whether it works, and whether it is watched",
                ))
                .subcommand(
                    clap::Command::new("watch")
                        .about("Watch the session of a work until it ends. hivemind starts this command itself")
                        .arg(identifier()),
                ),
        )
        .subcommand(
            group("work")
                .about("The works that this computer took from the server, and those of the record that the server keeps")
                .subcommand(words_on_the_record::complete())
                .subcommands(words_on_the_record::commands_that_take_a_name_alone())
                .subcommand(clap::Command::new("list").about(
                    "Print the works of the record that are not done: those that this session holds, those of other sessions, and those that nobody holds",
                ))
                .subcommand(
                    clap::Command::new("fail")
                        .about("Tell the server that the session did not do what the work asks")
                        .arg(identifier()),
                )
                .subcommand(
                    clap::Command::new("link")
                        .about("Tell the server that the session opened a pull request")
                        .arg(identifier())
                        .arg(word(
                            ADDRESS,
                            "The address of the pull request, https://<host>/<path>/<number>",
                        )),
                )
                .subcommand(
                    clap::Command::new("show")
                        .about("Print what a work asks, as it was handed over on the web")
                        .arg(identifier()),
                )
                .subcommand(clap::Command::new("take").about(
                    "Take one work from the server and start a session of the agent for it",
                )),
        )
}

fn on_the_record(act: Act, words: &ArgMatches) -> Option<Command> {
    order_in(act, words)
        .map(Box::new)
        .map(Command::WorkOnTheRecord)
}

fn completion_in(words: &ArgMatches) -> Option<Command> {
    order_in(Act::Complete, words).map(|order| {
        if NameOfAWork::of(&order.word).is_ok() {
            Command::WorkOnTheRecord(Box::new(order))
        } else {
            Command::WorkComplete(order.word.into())
        }
    })
}

fn names_an_organization_for_a_work_that_was_handed_over(words: &ArgMatches) -> bool {
    let Some(("work", words)) = words.subcommand() else {
        return false;
    };
    let Some(("complete", words)) = words.subcommand() else {
        return false;
    };
    order_in(Act::Complete, words).is_some_and(|order| {
        Identifier::of(&order.word).is_some() && order.given.place != Place::NotSaid
    })
}

fn command_of(words: &ArgMatches) -> Option<Command> {
    let (group, words) = words.subcommand()?;
    let (act, words) = words.subcommand()?;
    let given = |name| words.get_one::<OsString>(name).cloned();
    match (group, act) {
        ("branch", "show") => Some(Command::BranchShow {
            repository: words.get_one::<Repository>(REPOSITORY).cloned()?,
            branch: words.get_one::<Branch>(BRANCH).cloned()?,
        }),
        ("check", "run") => words_of_a_check::order_in(words).map(Command::CheckRun),
        ("check", "take") => Some(Command::CheckTake),
        ("hook", "add") => Some(Command::HookAdd),
        ("hook", "remove") => Some(Command::HookRemove),
        ("hook", "run") => Some(Command::HookRun),
        ("hook", "show") => Some(Command::HookShow),
        ("key", "set") => Some(Command::KeySet),
        ("question", "ask") => given(IDENTIFIER).map(Command::QuestionAsk),
        ("question", "settle") => given(IDENTIFIER).map(Command::QuestionSettle),
        ("session", "accompany") => words
            .get_one::<u32>(NUMBER)
            .copied()
            .map(Command::SessionAccompany),
        ("session", "list") => Some(Command::SessionList),
        ("session", "watch") => given(IDENTIFIER).map(Command::SessionWatch),
        ("work", "append") => order_in(Act::Request, words)
            .map(Box::new)
            .map(Command::WorkAppend),
        ("work", "claim") => on_the_record(Act::Claim, words),
        ("work", "complete") => completion_in(words),
        ("work", "fail") => given(IDENTIFIER).map(Command::WorkFail),
        ("work", "link") => Some(Command::WorkLink {
            work: given(IDENTIFIER)?,
            address: given(ADDRESS)?,
        }),
        ("work", "list") => Some(Command::WorkList),
        ("work", "note") => on_the_record(Act::Note, words),
        ("work", "add") => on_the_record(Act::Open, words),
        ("work", "release") => on_the_record(Act::Release, words),
        ("work", "request") => on_the_record(Act::Request, words),
        ("work", "show") => given(IDENTIFIER).map(Command::WorkShow),
        ("work", "start") => on_the_record(Act::Start, words),
        ("work", "take") => Some(Command::WorkTake),
        ("work", "tick") => on_the_record(Act::Tick, words),
        ("work", "untick") => on_the_record(Act::Untick, words),
        _ => None,
    }
}

fn usage_of_the_command_in(words: &[OsString]) -> Option<StyledStr> {
    let [_, group, act, ..] = words else {
        return None;
    };
    let mut commands = commands();
    commands.build();
    commands
        .find_subcommand_mut(group)?
        .find_subcommand_mut(act)
        .map(clap::Command::render_usage)
}

fn option_that_does_not_fit(failure: &Error) -> Option<String> {
    if !matches!(
        failure.kind(),
        ErrorKind::MissingRequiredArgument | ErrorKind::InvalidValue | ErrorKind::ValueValidation
    ) {
        return None;
    }
    failure
        .get(ContextKind::InvalidArg)
        .map(ContextValue::to_string)
}

fn failure_of_a_check_to_run(failure: &Error, words: &[OsString]) -> Option<Error> {
    let [_, group, act, ..] = words else {
        return None;
    };
    if group != "check" || act != "run" {
        return None;
    }
    let option = option_that_does_not_fit(failure)?;
    Some(of_a_check_to_run(
        failure.kind(),
        &format!("{option} is missing or has another form"),
    ))
}

fn of_a_check_to_run(kind: ErrorKind, what: &str) -> Error {
    let mut commands = commands();
    commands.build();
    let failure = Error::raw(kind, what);
    match commands
        .find_subcommand_mut("check")
        .and_then(|checks| checks.find_subcommand_mut("run"))
    {
        Some(run) => failure.format(run),
        None => failure,
    }
}

fn without_the_words_typed(mut failure: Error, words: &[OsString]) -> Error {
    if let Some(failure) = failure_of_a_check_to_run(&failure, words) {
        return failure;
    }
    let told: Vec<_> = failure.context().map(|(kind, _)| kind).collect();
    for kind in told {
        if kind != ContextKind::Usage {
            failure.remove(kind);
        }
    }
    if let Some(usage) = usage_of_the_command_in(words) {
        failure.insert(ContextKind::Usage, ContextValue::StyledStr(usage));
    }
    failure
}

fn update_to_the_version_in(words: &ArgMatches) -> Result<Command, Error> {
    let given: Vec<_> = words
        .get_many::<OsString>(VERSION)
        .into_iter()
        .flatten()
        .map(|word| word.to_str().and_then(Version::of))
        .collect();
    match given[..] {
        [] => Ok(Command::Update(None)),
        [Some(version)] => Ok(Command::Update(Some(version))),
        [None] | [_, _, ..] => Err(Error::raw(
            ErrorKind::ValueValidation,
            "hivemind update takes one version of three numbers with dots between them, such as 0.5.0, or no word for the newest release",
        )
        .format(&mut command_of_the_update())),
    }
}

pub fn command_in(words: impl IntoIterator<Item = OsString>) -> Result<Command, Error> {
    let words: Vec<_> = words.into_iter().collect();
    let read = commands()
        .try_get_matches_from(&words)
        .map_err(|failure| without_the_words_typed(failure, &words))?;
    if let Some((UPDATE, words)) = read.subcommand() {
        return update_to_the_version_in(words);
    }
    if names_an_organization_for_a_work_that_was_handed_over(&read) {
        return Err(Error::raw(
            ErrorKind::ArgumentConflict,
            "a work that was handed over takes no organization",
        )
        .format(&mut words_on_the_record::complete()));
    }
    match command_of(&read) {
        Some(Command::CheckRun(order)) if words_of_a_check::names_no_program(&order) => {
            Err(of_a_check_to_run(
                ErrorKind::InvalidValue,
                "the command behind -- names no program",
            ))
        }
        Some(command) => Ok(command),
        None => Err(Error::new(ErrorKind::InvalidSubcommand).with_cmd(&commands())),
    }
}
