use serde::Serialize;

#[derive(Serialize)]
pub struct Hook {
    r#type: &'static str,
    command: String,
    args: Vec<String>,
    timeout: u64,
}

#[derive(Serialize)]
pub struct Entry {
    hooks: [Hook; 1],
}

impl Hook {
    #[must_use]
    pub fn that_runs(program: &str, arguments: &[&str], seconds_until_its_end: u64) -> Self {
        Self {
            r#type: "command",
            command: program.to_owned(),
            args: arguments.iter().map(|word| (*word).to_owned()).collect(),
            timeout: seconds_until_its_end,
        }
    }
}

impl Entry {
    #[must_use]
    pub const fn with(hook: Hook) -> Self {
        Self { hooks: [hook] }
    }
}
