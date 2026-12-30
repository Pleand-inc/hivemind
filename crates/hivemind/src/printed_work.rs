use crate::one_line::in_one_line;
use crate::record_of_works::{Branch, Holder, Part, Place, Work, Works};

pub const HELD_BY_THIS_SESSION: &str = "Held by this session:";
const HELD_BY_OTHER_SESSIONS: &str = "Held by other sessions:";
pub const HELD_BY_NO_SESSION: &str = "Held by no session:";

#[must_use]
pub fn given(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

fn text_after(before: &str, value: Option<&str>) -> String {
    given(value).map_or_else(String::new, |value| {
        format!("{before}{}", in_one_line(value))
    })
}

fn line_of(label: &str, value: Option<&str>) -> Option<String> {
    let value = text_after("", value);
    (!value.is_empty()).then(|| format!("    {label}: {value}\n"))
}

fn line_of_the_place(place: &Place) -> Option<String> {
    match place {
        Place::NotSaid => None,
        Place::WithoutAnOrganization => Some("    without an organization\n".to_owned()),
        Place::Of(organization) => line_of("organization", Some(organization)),
    }
}

fn line_of_the_part(number: u32, part: &Part) -> String {
    let state = if part.done { "done" } else { "not done" };
    format!("    part {number}, {state}: {}\n", in_one_line(&part.text))
}

fn line_of_the_branch(branch: &Branch) -> String {
    let number = branch
        .pull_request
        .map_or_else(String::new, |number| format!(" #{number}"));
    format!(
        "    branch: {}:{}{number}\n",
        in_one_line(&branch.repository),
        in_one_line(&branch.name)
    )
}

#[must_use]
pub fn told_of(holder: &Holder) -> String {
    [
        text_after("", Some(&holder.session)),
        text_after(" on ", holder.computer.as_deref()),
        text_after(", ", holder.state.as_deref()),
        text_after(", last worked ", holder.worked_at.as_deref()),
    ]
    .concat()
}

#[must_use]
pub fn line_of_the_name(work: &Work) -> String {
    format!("  {}\n", work.name.text())
}

#[must_use]
pub fn entry_of(work: &Work, holder: Option<&Holder>) -> String {
    let before_the_parts = [
        Some(line_of_the_name(work)),
        line_of_the_place(&work.place),
        holder.map(|holder| format!("    holder: {}\n", told_of(holder))),
        line_of("request", work.request.as_deref()),
    ];
    let parts = work
        .numbered_parts()
        .map(|(number, part)| line_of_the_part(number, part));
    let after_the_parts = [
        line_of("what", work.what.as_deref()),
        line_of("progress", work.progress.as_deref()),
        line_of("waits", work.waits.as_deref()),
        line_of("next", work.next.as_deref()),
    ];
    before_the_parts
        .into_iter()
        .flatten()
        .chain(parts)
        .chain(after_the_parts.into_iter().flatten())
        .chain(work.branches.iter().map(line_of_the_branch))
        .collect()
}

fn group(label: &str, entries: String, without_an_entry: &str) -> String {
    let entries = if entries.is_empty() {
        format!("  {without_an_entry}\n")
    } else {
        entries
    };
    format!("{label}\n{entries}")
}

const fn words_without_an_entry(places_that_are_missing: &[Place]) -> &'static str {
    if places_that_are_missing.is_empty() {
        "none"
    } else {
        "none that was read"
    }
}

#[must_use]
pub fn entries_of(works: &[Work]) -> String {
    works.iter().map(|work| entry_of(work, None)).collect()
}

#[must_use]
pub fn group_of_this_session(entries: String, places_that_are_missing: &[Place]) -> String {
    group(
        HELD_BY_THIS_SESSION,
        entries,
        words_without_an_entry(places_that_are_missing),
    )
}

#[must_use]
pub fn groups_of(works: &Works, places_that_are_missing: &[Place]) -> String {
    let entries_of_others = works
        .others
        .iter()
        .map(|held| entry_of(&held.work, Some(&held.holder)))
        .collect();
    let entries_of_free_ones = works
        .free
        .iter()
        .map(|free| entry_of(&free.work, None))
        .collect();
    let of_the_others = [
        (HELD_BY_OTHER_SESSIONS, entries_of_others),
        (HELD_BY_NO_SESSION, entries_of_free_ones),
    ]
    .map(|(label, entries)| {
        group(
            label,
            entries,
            words_without_an_entry(places_that_are_missing),
        )
    })
    .concat();
    group_of_this_session(entries_of(&works.yours), places_that_are_missing) + &of_the_others
}

#[must_use]
pub fn names_of(places: &[Place]) -> String {
    let names: Vec<_> = places
        .iter()
        .map(|place| match place {
            Place::Of(organization) => in_one_line(organization),
            Place::WithoutAnOrganization | Place::NotSaid => {
                "those without an organization".to_owned()
            }
        })
        .collect();
    names.join(", ")
}

fn as_one_word_of_a_shell(text: &str) -> String {
    let is_plain = !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));
    if is_plain {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', r"'\''"))
    }
}

#[must_use]
pub fn option_that_names(place: &Place) -> Option<String> {
    match place {
        Place::NotSaid => None,
        Place::WithoutAnOrganization => Some("--without-organization".to_owned()),
        Place::Of(organization) => Some(format!(
            "--organization {}",
            as_one_word_of_a_shell(&in_one_line(organization))
        )),
    }
}

#[must_use]
pub fn command_that_claims(work: &Work) -> String {
    let name = work.name.text();
    let option =
        option_that_names(&work.place).map_or_else(String::new, |option| format!(" {option}"));
    if name.starts_with('-') {
        format!("hivemind work claim{option} -- {name}")
    } else {
        format!("hivemind work claim {name}{option}")
    }
}
