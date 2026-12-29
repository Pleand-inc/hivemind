use uuid::Uuid;

const LENGTHS_OF_THE_PARTS: [usize; 5] = [8, 4, 4, 4, 12];

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Identifier(String);

fn is_written_in_lower_case(part: &str) -> bool {
    part.bytes()
        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

impl Identifier {
    #[must_use]
    pub fn of(text: &str) -> Option<Self> {
        let is_a_uuid = text.split('-').map(str::len).eq(LENGTHS_OF_THE_PARTS)
            && text.split('-').all(is_written_in_lower_case);
        is_a_uuid.then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn made_at_random() -> Self {
        Self(Uuid::new_v4().hyphenated().to_string())
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }
}
