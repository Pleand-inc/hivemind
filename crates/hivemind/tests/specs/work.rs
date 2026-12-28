#![cfg(test)]

use hivemind::identifier::Identifier;

pub const KEY: &str = "k-3f9a";
pub const W: &str = "0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11";
pub const ANOTHER_WORK: &str = "5e2d9b41-77c3-4f0a-8d16-c3a90be4f752";
pub const THIRD_WORK: &str = "9f04c6be-1a83-4d2e-b7f5-60d8e21c3a97";
pub const FOURTH_WORK: &str = "c47a1e08-96d5-4b3f-8f20-7be1d25c9a63";
pub const OF_AN_EARLIER_PROGRAM: &str = "2f1d7a34-8a0e-4d0c-9a4b-6a4f0f8b1c22";
pub const RECORD_OF_AN_EARLIER_PROGRAM: &str = r#"{"id":"2f1d7a34-8a0e-4d0c-9a4b-6a4f0f8b1c22","asks":"Move the button","state":"started","told":true}"#;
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

pub fn answer_with_the_work(work: &str) -> String {
    ANSWER_WITH_W.replace(W, work)
}
