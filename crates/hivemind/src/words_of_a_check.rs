use clap::builder::{NonEmptyStringValueParser, ValueParser};
use clap::{Arg, ArgMatches, Command, value_parser};

use crate::check_on_another_computer::Order;

const ORGANIZATION: &str = "organization";
const ENDS_AFTER: &str = "ends-after";
const COMMAND: &str = "command";
const LONGEST_TIME_IN_SECONDS: &str = "3600";

#[must_use]
pub fn run() -> Command {
    Command::new("run")
        .about("Have another computer of an organization run a command on the code of this checkout, with what is not committed in it, and end as the command did. It ends with 75 when no other computer ran the command to its end")
        .arg(
            Arg::new(ORGANIZATION)
                .long(ORGANIZATION)
                .help("The organization whose computers can run it, by its name or its identifier")
                .required(true)
                .value_name("text")
                .value_parser(NonEmptyStringValueParser::new()),
        )
        .arg(
            Arg::new(ENDS_AFTER)
                .long(ENDS_AFTER)
                .help("The seconds after which the other computer ends the command")
                .default_value(LONGEST_TIME_IN_SECONDS)
                .value_name("seconds")
                .value_parser(value_parser!(u64).range(1..=3600)),
        )
        .arg(
            Arg::new(COMMAND)
                .help("The program and its words. It runs at the root of the checkout, without a shell")
                .required(true)
                .last(true)
                .num_args(1..)
                .value_parser(ValueParser::string()),
        )
}

#[must_use]
pub fn order_in(words: &ArgMatches) -> Option<Order> {
    Some(Order {
        organization: words.get_one::<String>(ORGANIZATION)?.clone(),
        command: words.get_many::<String>(COMMAND)?.cloned().collect(),
        ends_after_seconds: *words.get_one::<u64>(ENDS_AFTER)?,
    })
}

#[must_use]
pub fn names_no_program(order: &Order) -> bool {
    order.command.first().is_none_or(String::is_empty)
}
