use std::fmt;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::json::{Json, Object};

const HOOKS: &str = "hooks";
const EVENT: &str = "SessionStart";
const ARGUMENTS: [&str; 2] = ["hook", "run"];
const START_OF_THE_NAME_OF_THE_PROGRAM: &str = "hivemind";
const SECONDS_UNTIL_CLAUDE_CODE_ENDS_THE_HOOK: u64 = 10;

#[derive(Debug)]
pub enum Failure {
    HooksAreNoObject,
    EventIsNoList,
    PathIsNoText(PathBuf),
    NotPutIntoJson(serde_json::Error),
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HooksAreNoObject => write!(formatter, "its {HOOKS:?} is no object"),
            Self::EventIsNoList => write!(formatter, "its {EVENT:?} is no list"),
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

#[derive(Serialize)]
struct Hook {
    r#type: &'static str,
    command: String,
    args: [&'static str; 2],
    timeout: u64,
}

#[derive(Serialize)]
struct Entry {
    hooks: [Hook; 1],
}

fn hook_of(hivemind: &Path) -> Result<Hook, Failure> {
    Ok(Hook {
        r#type: "command",
        command: hivemind
            .to_str()
            .ok_or_else(|| Failure::PathIsNoText(hivemind.to_owned()))?
            .to_owned(),
        args: ARGUMENTS,
        timeout: SECONDS_UNTIL_CLAUDE_CODE_ENDS_THE_HOOK,
    })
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

fn replace_each_in_the_entry(entry: &mut Json, hivemind: &Path, new: &mut Option<Json>) -> bool {
    hooks_to_change_of(entry).is_none_or(|hooks| {
        holds_something_after(hooks, |hooks| {
            hooks.retain_mut(|hook| {
                program_of_a_hook_of_hivemind(hook, hivemind).is_none()
                    || new.take().is_some_and(|new| {
                        *hook = new;
                        true
                    })
            });
        })
    })
}

fn replace_each(
    hooks: &mut Object,
    hivemind: &Path,
    mut new: Option<Json>,
) -> Result<Option<Json>, Failure> {
    if hooks
        .get(EVENT)
        .is_some_and(|list| list.as_list().is_none())
    {
        return Err(Failure::EventIsNoList);
    }
    hooks.retain(|event, entries| {
        let new = if event == EVENT { &mut new } else { &mut None };
        entries.as_list_to_change().is_none_or(|entries| {
            holds_something_after(entries, |entries| {
                entries.retain_mut(|entry| replace_each_in_the_entry(entry, hivemind, new));
            })
        })
    });
    Ok(new)
}

fn hooks_in(settings: &mut Object) -> Result<Option<&mut Object>, Failure> {
    settings
        .get_mut(HOOKS)
        .map(|hooks| hooks.as_object_to_change().ok_or(Failure::HooksAreNoObject))
        .transpose()
}

pub fn put_in(settings: &mut Object, hivemind: &Path) -> Result<(), Failure> {
    let hook = hook_of(hivemind)?;
    let hooks = settings
        .entry(HOOKS.to_owned())
        .or_insert_with(|| Json::Object(Object::new()))
        .as_object_to_change()
        .ok_or(Failure::HooksAreNoObject)?;
    let new = Json::of(&hook).map_err(Failure::NotPutIntoJson)?;
    if replace_each(hooks, hivemind, Some(new))?.is_some() {
        let entry = Json::of(&Entry { hooks: [hook] }).map_err(Failure::NotPutIntoJson)?;
        hooks
            .entry(EVENT.to_owned())
            .or_insert_with(|| Json::List(Vec::new()))
            .as_list_to_change()
            .ok_or(Failure::EventIsNoList)?
            .push(entry);
    }
    Ok(())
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

pub fn program_of_the_hook_in(
    settings: &Object,
    hivemind: &Path,
) -> Result<Option<String>, Failure> {
    let Some(hooks) = settings.get(HOOKS) else {
        return Ok(None);
    };
    let Some(entries) = hooks
        .as_object()
        .ok_or(Failure::HooksAreNoObject)?
        .get(EVENT)
    else {
        return Ok(None);
    };
    Ok(entries
        .as_list()
        .ok_or(Failure::EventIsNoList)?
        .iter()
        .filter_map(hooks_of)
        .flatten()
        .find_map(|hook| program_of_a_hook_of_hivemind(hook, hivemind)))
}
