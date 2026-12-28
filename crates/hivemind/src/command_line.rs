use std::ffi::OsString;

use clap::error::{ContextKind, ErrorKind};
use clap::{ArgMatches, Error};

pub enum Command {
    KeySet,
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
}

fn command_of(words: &ArgMatches) -> Option<Command> {
    let (group, words) = words.subcommand()?;
    let (act, _) = words.subcommand()?;
    match (group, act) {
        ("key", "set") => Some(Command::KeySet),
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
