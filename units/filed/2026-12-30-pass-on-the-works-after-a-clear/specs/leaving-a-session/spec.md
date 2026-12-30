# leaving-a-session

## MODIFIED Requirements

### Requirement: The hook does nothing else at the end of a session

At a `SessionEnd` the hook starts no companion and ends none, asks for no works, and keeps nothing on the computer, neither of the leaving nor of its failure. What it does at an end with `clear` is in the spec `following-a-cleared-session`, and is a note of the session and nothing else.

#### Scenario: What an end leaves

- **WHEN** S has no companion, in another case has one, and the hook runs for S, each once while the server takes the leaving and once while it answers with 500
- **THEN** no process of `hivemind` runs after it that did not run before, the companion that was there is there, the server got no `GET /works`, and the folder that `HOME` names and the one for temporary files hold the files that they held, with their bytes

#### Scenario: An end by `/clear`

- **WHEN** S has a companion, in another case has none, and the hook runs for S with `clear` as `reason`
- **THEN** the companion that was there is there and no other process of `hivemind` runs after it, the server got no request of the hook, and the folder that `HOME` names holds the note of S in `~/.hivemind/cleared` beside the files that it held, and the one for temporary files the files that it held

#### Scenario: An end that is no leaving

- **WHEN** S has no companion, and the hook runs for S with `clear` as `reason`, and in another case with `prompt_input_exit` for a session that the record of a work names
- **THEN** no process of `hivemind` runs after it that did not run before

