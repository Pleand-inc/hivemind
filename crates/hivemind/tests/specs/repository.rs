#![cfg(test)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::computer::text_of;

const READ_A_WORKFLOW: &str = r#"
import { readFileSync } from "node:fs";
import { parse } from "yaml";
const text = readFileSync(process.argv[1], "utf8");
process.stdout.write(JSON.stringify(parse(text, { schema: "failsafe" })));
"#;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Event {
    WithoutAFilter(String),
    Filtered(BTreeMap<String, Vec<String>>),
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Needs {
    #[default]
    Nothing,
    One(String),
    Several(Vec<String>),
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Step {
    pub name: Option<String>,
    pub id: Option<String>,
    pub uses: Option<String>,
    #[serde(default)]
    pub with: BTreeMap<String, String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    pub run: Option<String>,
    pub working_directory: Option<String>,
    pub timeout_minutes: Option<String>,
    #[serde(rename = "if")]
    pub condition: Option<String>,
    pub continue_on_error: Option<String>,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Job {
    #[serde(default)]
    pub needs: Needs,
    pub runs_on: String,
    pub timeout_minutes: String,
    pub strategy: Option<IgnoredAny>,
    #[serde(default)]
    pub permissions: BTreeMap<String, String>,
    #[serde(default)]
    pub outputs: BTreeMap<String, String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(rename = "if")]
    pub condition: Option<String>,
    pub continue_on_error: Option<String>,
    pub steps: Vec<Step>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workflow {
    #[serde(rename = "name")]
    _name: String,
    #[serde(rename = "defaults")]
    _defaults: IgnoredAny,
    pub on: BTreeMap<String, Event>,
    pub permissions: BTreeMap<String, String>,
    pub concurrency: BTreeMap<String, String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    pub jobs: BTreeMap<String, Job>,
}

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

pub fn text_of_the_file(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap()
}

pub fn workflow(name: &str) -> Workflow {
    let file = root().join(".github/workflows").join(name);
    let read = Command::new("node")
        .args(["--input-type=module", "--eval", READ_A_WORKFLOW])
        .arg(file)
        .current_dir(root().join("code-checks"))
        .output()
        .unwrap();
    assert!(read.status.success(), "{}", text_of(&read));
    serde_json::from_slice(&read.stdout).unwrap()
}

pub fn bash(commands: &str) -> Command {
    let mut command = Command::new("bash");
    command.args(["--noprofile", "--norc", "-eo", "pipefail", "-c", commands]);
    command
}

impl Needs {
    pub fn jobs(&self) -> Vec<&str> {
        match self {
            Self::Nothing => Vec::new(),
            Self::One(job) => vec![job],
            Self::Several(jobs) => jobs.iter().map(String::as_str).collect(),
        }
    }
}

impl Step {
    pub fn commands(&self) -> &str {
        self.run.as_deref().unwrap_or_default()
    }
}

impl Job {
    pub fn step(&self, name: &str) -> &Step {
        self.steps
            .iter()
            .find(|step| step.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no step {name}"))
    }

    pub fn commands(&self) -> Vec<&str> {
        self.steps
            .iter()
            .filter_map(|step| step.run.as_deref())
            .collect()
    }
}

fn section_of(text: &str, heading: &str) -> String {
    let level = heading.split(' ').next().unwrap();
    let mut lines = text.lines().skip_while(|line| *line != heading);
    assert!(lines.next().is_some(), "no section {heading}");
    let mut in_a_block = false;
    lines
        .take_while(|line| {
            if line.starts_with("```") {
                in_a_block = !in_a_block;
            }
            let marks = line.split(' ').next().unwrap_or_default();
            let is_a_heading = !marks.is_empty() && marks.chars().all(|mark| mark == '#');
            in_a_block || !is_a_heading || marks.len() > level.len()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn section_of_the_readme(heading: &str) -> String {
    section_of(&text_of_the_file("README.md"), heading)
}

pub fn lines_of_the_readme(heading: &str, block: usize) -> String {
    section_of_the_readme(heading)
        .split("```")
        .filter_map(|part| part.strip_prefix("sh\n"))
        .nth(block)
        .unwrap_or_else(|| panic!("no block {block} in {heading}"))
        .to_owned()
}
