use std::ffi::OsString;

use clap::builder::ValueParser;
use clap::error::{ContextKind, ErrorKind};
use clap::{Arg, ArgMatches, Error};

const IDENTIFIER: &str = "identifier";

pub enum Command {
    KeySet,
    WorkShow(OsString),
    WorkTake,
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
            group("key")
                .about("The key by which this computer speaks to the server")
                .subcommand(
                    clap::Command::new("set")
                        .about("Keep the key that is piped in, in the place of the one before"),
                ),
        )
        .subcommand(
            group("work")
                .about("The works that this computer took from the server")
                .subcommand(
                    clap::Command::new("show")
                        .about("Print what a work asks, as it was handed over on the web")
                        .arg(
                            Arg::new(IDENTIFIER)
                                .help("The identifier of the work")
                                .required(true)
                                .value_parser(ValueParser::os_string()),
                        ),
                )
                .subcommand(clap::Command::new("take").about(
                    "Take one work from the server and start a session of the agent for it",
                )),
        )
}

fn command_of(words: &ArgMatches) -> Option<Command> {
    let (group, words) = words.subcommand()?;
    let (act, words) = words.subcommand()?;
    match (group, act) {
        ("key", "set") => Some(Command::KeySet),
        ("work", "show") => words
            .get_one::<OsString>(IDENTIFIER)
            .cloned()
            .map(Command::WorkShow),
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
