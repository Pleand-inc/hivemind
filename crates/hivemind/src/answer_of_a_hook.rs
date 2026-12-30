use serde::Serialize;

const EVENT: &str = "SessionStart";

#[derive(Serialize)]
struct ForTheSession {
    #[serde(rename = "hookEventName")]
    event: &'static str,
    #[serde(rename = "additionalContext")]
    text: String,
}

#[derive(Serialize)]
pub struct AnswerAtAStart {
    #[serde(rename = "hookSpecificOutput", skip_serializing_if = "Option::is_none")]
    for_the_session: Option<ForTheSession>,
    #[serde(rename = "systemMessage", skip_serializing_if = "Option::is_none")]
    for_the_person: Option<String>,
}

impl AnswerAtAStart {
    #[must_use]
    pub fn of(for_the_session: Option<String>, lines_for_the_person: &[String]) -> Self {
        Self {
            for_the_session: for_the_session.map(|text| ForTheSession { event: EVENT, text }),
            for_the_person: (!lines_for_the_person.is_empty())
                .then(|| lines_for_the_person.join("\n")),
        }
    }

    pub fn output(&self) -> Result<String, serde_json::Error> {
        if self.for_the_session.is_none() && self.for_the_person.is_none() {
            Ok(String::new())
        } else {
            serde_json::to_string(self).map(|object| object + "\n")
        }
    }
}
