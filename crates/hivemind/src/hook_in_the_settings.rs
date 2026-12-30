use std::fmt;
use std::path::{Path, PathBuf};

use crate::entry_of_a_hook::Hook;
use crate::json::{Json, Object};

const HOOKS: &str = "hooks";
const MATCHER: &str = "matcher";
const EVENTS: [Event; 2] = [Event::Start, Event::End];
const ARGUMENTS: [&str; 2] = ["hook", "run"];
const START_OF_THE_NAME_OF_THE_PROGRAM: &str = "hivemind";
const SECONDS_UNTIL_CLAUDE_CODE_ENDS_THE_HOOK: u64 = 10;

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Start,
    End,
}

#[derive(Debug, Default)]
pub struct Programs {
    pub at_a_start: Option<String>,
    pub at_an_end: Option<String>,
}

#[derive(Debug)]
pub enum Failure {
    HooksAreNoObject,
    EventIsNoList(Event),
    PathIsNoText(PathBuf),
    NotPutIntoJson(serde_json::Error),
}

impl Event {
    const fn name(self) -> &'static str {
        match self {
            Self::Start => "SessionStart",
            Self::End => "SessionEnd",
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HooksAreNoObject => write!(formatter, "its {HOOKS:?} is no object"),
            Self::EventIsNoList(event) => write!(formatter, "its {:?} is no list", event.name()),
            Self::PathIsNoText(path) => write!(
                formatter,
                "the path of hivemind {} cannot stand in it, because it is no text in UTF-8",
                path.display()
            ),
            Self::NotPutIntoJson(cause) => {
                write!(formatter, "the hook could not be put into JSON: {cause}")
            }
        }
    }
}

fn hook_of(hivemind: &Path) -> Result<Hook, Failure> {
    let program = hivemind
        .to_str()
        .ok_or_else(|| Failure::PathIsNoText(hivemind.to_owned()))?;
    Ok(Hook::that_runs(
        program,
        &ARGUMENTS,
        SECONDS_UNTIL_CLAUDE_CODE_ENDS_THE_HOOK,
    ))
}

fn program_of_a_hook_of_hivemind(hook: &Json, hivemind: &Path) -> Option<String> {
    let hook = hook.as_object()?;
    let arguments = hook.get("args")?.as_list()?;
    let command = hook.get("command")?.as_text()?;
    let is_one_of_hivemind = arguments.len() == ARGUMENTS.len()
        && arguments
            .iter()
            .zip(ARGUMENTS)
            .all(|(argument, own)| argument.as_text().is_some_and(|text| text == own))
        && (Path::new(&command) == hivemind
            || Path::new(&command)
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(START_OF_THE_NAME_OF_THE_PROGRAM)));
    is_one_of_hivemind.then_some(command)
}

fn hooks_of(entry: &Json) -> Option<&[Json]> {
    entry.as_object()?.get(HOOKS)?.as_list()
}

fn hooks_to_change_of(entry: &mut Json) -> Option<&mut Vec<Json>> {
    entry
        .as_object_to_change()?
        .get_mut(HOOKS)?
        .as_list_to_change()
}

fn holds_something_after<T>(list: &mut Vec<T>, change: impl FnOnce(&mut Vec<T>)) -> bool {
    let before = list.len();
    change(list);
    before == list.len() || !list.is_empty()
}

fn runs_whatever_brought_the_event(entry: &Json) -> bool {
    entry
        .as_object()
        .is_some_and(|entry| !entry.contains_key(MATCHER))
}

fn replace_each_in_the_entry(entry: &mut Json, hivemind: &Path, new: &mut Option<Json>) -> bool {
    let takes_the_new_one = runs_whatever_brought_the_event(entry);
    hooks_to_change_of(entry).is_none_or(|hooks| {
        holds_something_after(hooks, |hooks| {
            hooks.retain_mut(|hook| {
                program_of_a_hook_of_hivemind(hook, hivemind).is_none()
                    || new.take_if(|_| takes_the_new_one).is_some_and(|new| {
                        *hook = new;
                        true
                    })
            });
        })
    })
}

fn entry_with(hook: Json) -> Json {
    Json::Object(Object::from([(HOOKS.to_owned(), Json::List(vec![hook]))]))
}

fn entries_under(event: Event, hooks: &Object) -> Result<&[Json], Failure> {
    hooks.get(event.name()).map_or(Ok(&[]), |entries| {
        entries.as_list().ok_or(Failure::EventIsNoList(event))
    })
}

fn replace_each(hooks: &mut Object, hivemind: &Path, new: Option<&Json>) -> Result<(), Failure> {
    for event in EVENTS {
        entries_under(event, hooks)?;
    }
    hooks.retain(|name, entries| {
        let is_an_event_of_the_hook = EVENTS.iter().any(|event| event.name() == name);
        let mut new = new.filter(|_| is_an_event_of_the_hook).cloned();
        entries.as_list_to_change().is_none_or(|entries| {
            holds_something_after(entries, |entries| {
                entries.retain_mut(|entry| replace_each_in_the_entry(entry, hivemind, &mut new));
                entries.extend(new.map(entry_with));
            })
        })
    });
    Ok(())
}

fn hooks_in(settings: &mut Object) -> Result<Option<&mut Object>, Failure> {
    settings
        .get_mut(HOOKS)
        .map(|hooks| hooks.as_object_to_change().ok_or(Failure::HooksAreNoObject))
        .transpose()
}

pub fn put_in(settings: &mut Object, hivemind: &Path) -> Result<(), Failure> {
    let new = Json::of(&hook_of(hivemind)?).map_err(Failure::NotPutIntoJson)?;
    let hooks = settings
        .entry(HOOKS.to_owned())
        .or_insert_with(|| Json::Object(Object::new()))
        .as_object_to_change()
        .ok_or(Failure::HooksAreNoObject)?;
    for event in EVENTS {
        hooks
            .entry(event.name().to_owned())
            .or_insert_with(|| Json::List(Vec::new()));
    }
    replace_each(hooks, hivemind, Some(&new))
}

pub fn take_out(settings: &mut Object, hivemind: &Path) -> Result<(), Failure> {
    let Some(hooks) = hooks_in(settings)? else {
        return Ok(());
    };
    let events = hooks.len();
    replace_each(hooks, hivemind, None)?;
    if hooks.is_empty() && events > 0 {
        settings.shift_remove(HOOKS);
    }
    Ok(())
}

pub fn programs_of_the_hook_in(settings: &Object, hivemind: &Path) -> Result<Programs, Failure> {
    let Some(hooks) = settings.get(HOOKS) else {
        return Ok(Programs::default());
    };
    let hooks = hooks.as_object().ok_or(Failure::HooksAreNoObject)?;
    let program_under = |event| {
        entries_under(event, hooks).map(|entries| {
            entries
                .iter()
                .filter_map(hooks_of)
                .flatten()
                .find_map(|hook| program_of_a_hook_of_hivemind(hook, hivemind))
        })
    };
    Ok(Programs {
        at_a_start: program_under(Event::Start)?,
        at_an_end: program_under(Event::End)?,
    })
}
