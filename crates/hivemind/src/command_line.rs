use std::ffi::OsString;

use clap::builder::ValueParser;
use clap::error::{ContextKind, ErrorKind};
use clap::{Arg, ArgMatches, Error, value_parser};

const IDENTIFIER: &str = "identifier";
const ADDRESS: &str = "address";
const NUMBER: &str = "number";

pub enum Command {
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
    WorkComplete(OsString),
    WorkFail(OsString),
    WorkLink { work: OsString, address: OsString },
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

fn commands() -> clap::Command {
    group("hivemind")
        .version(env!("CARGO_PKG_VERSION"))
        .about(env!("CARGO_PKG_DESCRIPTION"))
        .subcommand(
            group("hook")
                .about("The hook by which an open session of Claude Code has this computer take work")
                .subcommand(clap::Command::new("add").about(
                    "Put the hook into the settings of Claude Code, for the sessions that begin from now on",
                ))
                .subcommand(clap::Command::new("remove").about(
                    "Take the hook out of the settings of Claude Code, and have the open sessions take no more work",
                ))
                .subcommand(clap::Command::new("run").about(
                    "Have the session that begins take work. Claude Code runs this command itself, and you have no need of it",
                ))
                .subcommand(clap::Command::new("show").about(
                    "Print whether this computer asks for work: the hook, the companions of the open sessions, and what the last round met. Print also whether the sessions of works tell the server when they ask for a permission",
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
                        .about("Take work for as long as an open session lives. hivemind starts this command itself, and you have no need of it")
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
                .about("The works that this computer took from the server")
                .subcommand(
                    clap::Command::new("complete")
                        .about("Tell the server that the session did what the work asks")
                        .arg(identifier()),
                )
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

fn command_of(words: &ArgMatches) -> Option<Command> {
    let (group, words) = words.subcommand()?;
    let (act, words) = words.subcommand()?;
    let given = |name| words.get_one::<OsString>(name).cloned();
    match (group, act) {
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
        ("work", "complete") => given(IDENTIFIER).map(Command::WorkComplete),
        ("work", "fail") => given(IDENTIFIER).map(Command::WorkFail),
        ("work", "link") => Some(Command::WorkLink {
            work: given(IDENTIFIER)?,
            address: given(ADDRESS)?,
        }),
        ("work", "show") => given(IDENTIFIER).map(Command::WorkShow),
        ("work", "take") => Some(Command::WorkTake),
        _ => None,
    }
}

fn without_the_words_typed(mut failure: Error) -> Error {
    let told: Vec<_> = failure.context().map(|(kind, _)| kind).collect();
    for kind in told {
        if kind != ContextKind::Usage {
            failure.remove(kind);
        }
    }
    failure
}

pub fn command_in(words: impl IntoIterator<Item = OsString>) -> Result<Command, Error> {
    let words = commands()
        .try_get_matches_from(words)
        .map_err(without_the_words_typed)?;
    command_of(&words).ok_or_else(|| Error::new(ErrorKind::InvalidSubcommand).with_cmd(&commands()))
}
