#![cfg(test)]

use hivemind::identifier::Identifier;

pub const KEY: &str = "k-3f9a";
pub const W: &str = "0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11";
pub const ANOTHER_WORK: &str = "5e2d9b41-77c3-4f0a-8d16-c3a90be4f752";
pub const ANSWER_WITH_W: &str = r#"{"work":{"id":"0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11","kind":"session","heldForSeconds":300,"asks":"Move the button to the left"}}"#;
pub const ANSWER_WITHOUT_A_WORK: &str = r#"{"work":null}"#;

pub fn id_of(work: &str) -> Identifier {
    Identifier::of(work).unwrap()
}

pub fn w() -> Identifier {
    id_of(W)
}

pub fn answer_with_w_held_for(seconds: u64) -> String {
    ANSWER_WITH_W.replace("300", &seconds.to_string())
}

pub fn answer_with_another_work() -> String {
    ANSWER_WITH_W.replace(W, ANOTHER_WORK)
}
