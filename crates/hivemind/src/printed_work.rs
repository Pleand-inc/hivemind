use crate::one_line::in_one_line;
use crate::record_of_works::{
    Act, Branch, Holder, ListedWork, Part, Place, SessionOfAPerson, Work, WorkOfAnotherSession,
    Works,
};

pub const HELD_BY_THIS_SESSION: &str = "Held by this session:";
const FOR_THE_PERSON_OF_THIS_COMPUTER: &str =
    "For the person of this computer, and held by no session:";
pub const OPENED_BY_THIS_SESSION: &str = "Opened by this session for a person:";
const HELD_BY_OTHER_SESSIONS: &str = "Held by other sessions:";
pub const HELD_BY_NO_SESSION: &str = "Held by no session:";
const LINE_ON_NO_HOLDER: &str = "    held by no session\n";
const LINE_ON_THE_END: &str = "    done\n";

pub struct Entry {
    pub work: Work,
    lines_on_persons: String,
}

pub struct Groups {
    pub held: Vec<Entry>,
    pub for_the_person: Vec<Entry>,
    pub opened: Vec<Entry>,
    pub of_others: Vec<Entry>,
    pub free: Vec<Entry>,
}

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

fn told_of_a_session(session: &SessionOfAPerson) -> String {
    [
        text_after("", Some(&session.session)),
        text_after(" of ", session.person.as_deref()),
        text_after(" on ", session.computer.as_deref()),
    ]
    .concat()
}

#[must_use]
pub fn told_of(holder: &Holder) -> String {
    [
        told_of_a_session(&holder.who),
        text_after(", ", holder.state.as_deref()),
        text_after(", last worked ", holder.worked_at.as_deref()),
    ]
    .concat()
}

#[must_use]
pub fn line_of_the_name(work: &Work) -> String {
    format!("  {}\n", work.name.text())
}

fn line_of_the_holder(holder: &Holder) -> String {
    format!("    holder: {}\n", told_of(holder))
}

fn line_of_the_person(person: Option<&str>) -> String {
    line_of("for", person).unwrap_or_default()
}

fn lines_of_the_opener_and_the_person(listed: &ListedWork) -> String {
    let opener = listed.opener.as_ref().map_or_else(String::new, |opener| {
        format!("    opener: {}\n", told_of_a_session(opener))
    });
    opener + &line_of_the_person(listed.person.as_deref())
}

impl Entry {
    #[must_use]
    pub fn after_a_command(work: Work, person: Option<&str>) -> Self {
        Self {
            work,
            lines_on_persons: line_of_the_person(person),
        }
    }

    fn of(listed: ListedWork) -> Self {
        Self {
            lines_on_persons: lines_of_the_opener_and_the_person(&listed),
            work: listed.work,
        }
    }

    fn of_another_session(held: WorkOfAnotherSession) -> Self {
        Self {
            lines_on_persons: line_of_the_holder(&held.holder)
                + &lines_of_the_opener_and_the_person(&held.listed),
            work: held.listed.work,
        }
    }

    fn of_an_opened(listed: ListedWork, line_on_how_it_stands: &str) -> Self {
        Self {
            lines_on_persons: format!(
                "{line_on_how_it_stands}{}",
                line_of_the_person(listed.person.as_deref())
            ),
            work: listed.work,
        }
    }

    #[must_use]
    pub fn with_each_long_text(&self, changed: impl Fn(&str) -> String) -> Self {
        Self {
            work: self.work.with_each_long_text(changed),
            lines_on_persons: self.lines_on_persons.clone(),
        }
    }

    #[must_use]
    pub fn text(&self) -> String {
        let work = &self.work;
        let before_the_parts = [
            Some(line_of_the_name(work)),
            line_of_the_place(&work.place),
            Some(self.lines_on_persons.clone()),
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
}

impl Groups {
    #[must_use]
    pub fn of(works: Works) -> Self {
        let (opened_and_held, of_others): (Vec<_>, Vec<_>) = works
            .others
            .into_iter()
            .partition(|held| held.listed.was_opened_by_the_session());
        let (opened_and_free, others_that_are_free): (Vec<_>, Vec<_>) = works
            .free
            .into_iter()
            .map(|free| free.listed)
            .partition(ListedWork::was_opened_by_the_session);
        let (for_the_person, free): (Vec<_>, Vec<_>) = others_that_are_free
            .into_iter()
            .partition(ListedWork::is_for_the_person_of_the_computer);
        let opened = opened_and_held
            .into_iter()
            .map(|held| Entry::of_an_opened(held.listed, &line_of_the_holder(&held.holder)))
            .chain(
                opened_and_free
                    .into_iter()
                    .map(|listed| Entry::of_an_opened(listed, LINE_ON_NO_HOLDER)),
            )
            .chain(
                works
                    .done
                    .into_iter()
                    .flatten()
                    .map(|listed| Entry::of_an_opened(listed, LINE_ON_THE_END)),
            )
            .collect();
        Self {
            held: works.yours.into_iter().map(Entry::of).collect(),
            for_the_person: for_the_person.into_iter().map(Entry::of).collect(),
            opened,
            of_others: of_others
                .into_iter()
                .map(Entry::of_another_session)
                .collect(),
            free: free.into_iter().map(Entry::of).collect(),
        }
    }

    #[must_use]
    pub fn text(&self, places_that_are_missing: &[Place]) -> String {
        let words = words_without_an_entry(places_that_are_missing);
        [
            group_of_this_session(texts_of(&self.held), places_that_are_missing),
            group_when_it_has_lines(
                FOR_THE_PERSON_OF_THIS_COMPUTER,
                &texts_of(&self.for_the_person),
            ),
            group_when_it_has_lines(OPENED_BY_THIS_SESSION, &texts_of(&self.opened)),
            group(HELD_BY_OTHER_SESSIONS, texts_of(&self.of_others), words),
            group(HELD_BY_NO_SESSION, texts_of(&self.free), words),
        ]
        .concat()
    }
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

fn texts_of(entries: &[Entry]) -> String {
    entries.iter().map(Entry::text).collect()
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
pub fn group_when_it_has_lines(label: &str, lines: &str) -> String {
    if lines.is_empty() {
        String::new()
    } else {
        format!("{label}\n{lines}")
    }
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
pub fn option_that_names_the_person(person: &str) -> String {
    format!("--for {}", as_one_word_of_a_shell(&in_one_line(person)))
}

#[must_use]
pub fn command_for_the_work(act: Act, name: &str, place: &Place) -> String {
    let word = act.word();
    let option = option_that_names(place).map_or_else(String::new, |option| format!(" {option}"));
    if name.starts_with('-') {
        format!("hivemind work {word}{option} -- {name}")
    } else {
        format!("hivemind work {word} {name}{option}")
    }
}

#[must_use]
pub fn command_that_claims(work: &Work) -> String {
    command_for_the_work(Act::Claim, work.name.text(), &work.place)
}
