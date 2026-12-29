# telling-a-session-its-works

## MODIFIED Requirements

### Requirement: The text goes to the session alone

The hook prints one object in JSON to its standard output, with the reminder in `hookSpecificOutput.additionalContext` beside `"hookEventName":"SessionStart"`. No other field of it holds a work. The standard error is empty. When the works were not read, the person can get a line of their own, as the spec `telling-a-person-what-to-mend` says, and the reminder is the same with it and without it.

#### Scenario: What Claude Code gets

- **WHEN** S holds a work whose request holds `"`, `\` and an emoji
- **THEN** the standard output is one object in JSON that has the field `hookSpecificOutput` alone, with `"hookEventName":"SessionStart"` and the reminder, in which the request stands with these characters, and the standard error is empty

#### Scenario: A line for the person beside it

- **WHEN** the server answers with 401, and the hook runs for S with `startup` as the `source` of its input, and in another case with `compact`
- **THEN** the object has the fields `hookSpecificOutput` and `systemMessage` in the first case and `hookSpecificOutput` alone in the second, and `hookSpecificOutput` is the same in both
