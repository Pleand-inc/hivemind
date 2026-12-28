#![cfg(test)]

use hivemind::identifier::Identifier;

pub const KEY: &str = "k-3f9a";
pub const W: &str = "0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11";
pub const ANOTHER_WORK: &str = "5e2d9b41-77c3-4f0a-8d16-c3a90be4f752";

pub fn id_of(work: &str) -> Identifier {
    Identifier::of(work).unwrap()
}

pub fn w() -> Identifier {
    id_of(W)
}
