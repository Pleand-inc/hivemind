use std::collections::HashSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::identifier::Identifier;

const MOST_REPOSITORIES: usize = 100;
const LONGEST_NAME: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct NamedRepository {
    pub organization: Identifier,
    pub repository: String,
}

#[derive(Clone, Debug)]
pub struct CheckedRepository {
    pub name: NamedRepository,
    pub folder: PathBuf,
    pub reads: Vec<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WrittenRepository {
    organization: Identifier,
    repository: String,
    folder: PathBuf,
    #[serde(default)]
    reads: Vec<PathBuf>,
}

#[must_use]
pub fn is_a_name(text: &str) -> bool {
    (1..=LONGEST_NAME).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
}

fn repository_in(written: WrittenRepository) -> Option<CheckedRepository> {
    let is_of_its_form = is_a_name(&written.repository)
        && written.folder.is_absolute()
        && written.reads.iter().all(|path| path.is_absolute());
    is_of_its_form.then_some(CheckedRepository {
        name: NamedRepository {
            organization: written.organization,
            repository: written.repository,
        },
        folder: written.folder,
        reads: written.reads,
    })
}

pub fn repositories_in(written: Vec<WrittenRepository>) -> Option<Vec<CheckedRepository>> {
    if written.len() > MOST_REPOSITORIES {
        return None;
    }
    let repositories: Vec<_> = written
        .into_iter()
        .map(repository_in)
        .collect::<Option<_>>()?;
    let names: HashSet<_> = repositories
        .iter()
        .map(|repository| &repository.name)
        .collect();
    (names.len() == repositories.len()).then_some(repositories)
}
