use std::fmt::Display;

const OTHER_LINE_ENDS_OF_ONE_CHARACTER: [char; 4] = ['\r', '\u{85}', '\u{2028}', '\u{2029}'];

#[must_use]
pub fn with_line_feeds_alone(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace(OTHER_LINE_ENDS_OF_ONE_CHARACTER, "\n")
}

#[must_use]
pub fn without_control_characters(line: &str) -> String {
    line.chars()
        .filter(|character| *character == '\t' || !character.is_control())
        .collect()
}

#[must_use]
pub fn in_one_line(text: &str) -> String {
    without_control_characters(&with_line_feeds_alone(text).replace('\n', " "))
}

#[must_use]
pub fn as_a_sentence(cause: &impl Display) -> String {
    let cause = in_one_line(&cause.to_string());
    if cause.ends_with('.') {
        cause
    } else {
        cause + "."
    }
}
