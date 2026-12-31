use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::time::Duration;

use crate::ending_signals::EndingSignals;
use crate::files_as_a_commit::text_of;
use crate::git::git_in;
use crate::program_until_a_signal::{Failure, run};

const LONGEST_WAIT_FOR_THE_REMOTE: Duration = Duration::from_secs(30);
const BRANCHES_OF_THE_REMOTE: &str = "refs/remotes/origin/";
const BRANCHES: &str = "refs/heads/";

pub fn address_of_the_remote_of(
    repository: &Path,
    signals: &EndingSignals,
) -> Result<Option<String>, Failure> {
    text_of(
        git_in(repository).args(["config", "--get", "remote.origin.url"]),
        signals,
    )
}

fn commits_by_branch(lines: &str, beginning: &str) -> HashMap<String, String> {
    lines
        .lines()
        .filter_map(|line| {
            let (commit, name) = line.split_once(['\t', ' '])?;
            let branch = name.strip_prefix(beginning)?;
            Some((branch.to_owned(), commit.to_owned()))
        })
        .collect()
}

fn told_by_the_remote_of(
    repository: &Path,
    signals: &EndingSignals,
) -> Result<Option<HashMap<String, String>>, Failure> {
    let told = run(
        git_in(repository).args(["ls-remote", "--heads", "origin"]),
        LONGEST_WAIT_FOR_THE_REMOTE,
        signals,
    );
    match told {
        Ok(told) => Ok(told
            .succeeded
            .then(|| commits_by_branch(&String::from_utf8_lossy(&told.output), BRANCHES))),
        Err(Failure::NotOverWithin(_)) => Ok(None),
        Err(cause) => Err(cause),
    }
}

pub fn commits_at_the_remote_of(
    repository: &Path,
    signals: &EndingSignals,
) -> Result<Option<BTreeSet<String>>, Failure> {
    let Some(told) = told_by_the_remote_of(repository, signals)? else {
        return Ok(None);
    };
    if told.is_empty() {
        return Ok(Some(BTreeSet::new()));
    }
    let known = text_of(
        git_in(repository).args([
            "for-each-ref",
            "--format=%(objectname) %(refname)",
            BRANCHES_OF_THE_REMOTE,
        ]),
        signals,
    )?
    .unwrap_or_default();
    let known = commits_by_branch(&known, BRANCHES_OF_THE_REMOTE);
    let here = text_of(
        git_in(repository)
            .args(["rev-list", "--ignore-missing", "--no-walk=unsorted"])
            .args(told.values()),
        signals,
    )?
    .unwrap_or_default();
    let here: HashSet<_> = here.lines().collect();
    Ok(Some(
        told.iter()
            .filter_map(|(branch, commit)| {
                if here.contains(commit.as_str()) {
                    Some(commit)
                } else {
                    known.get(branch)
                }
            })
            .cloned()
            .collect(),
    ))
}
