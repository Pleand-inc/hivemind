use hivemind_rules::{ALLOW, DENY, decision_on};

const ALLOWS: &str = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#;
const DENIES: &str = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"The person who handed the work over denied this on the web."}}}"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny,
}

impl Decision {
    #[must_use]
    pub fn in_the_text(text: &str) -> Option<Self> {
        match text {
            "allow" => Some(Self::Allow),
            "deny" => Some(Self::Deny),
            _ => None,
        }
    }

    const fn number(self) -> u8 {
        match self {
            Self::Allow => ALLOW,
            Self::Deny => DENY,
        }
    }

    const fn of(number: u8) -> Option<Self> {
        match number {
            ALLOW => Some(Self::Allow),
            DENY => Some(Self::Deny),
            _ => None,
        }
    }

    #[must_use]
    pub fn on_the_answer(self, cut: bool, is_open: bool) -> Option<Self> {
        Self::of(decision_on(self.number(), cut, is_open))
    }

    #[must_use]
    pub const fn output(self) -> &'static str {
        match self {
            Self::Allow => ALLOWS,
            Self::Deny => DENIES,
        }
    }
}
