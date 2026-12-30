# hook-of-claude-code

## MODIFIED Requirements

### Requirement: The hook does not hold the session back

`hivemind hook run` waits for the companion to begin, for 2 seconds at most, for the answer to its one `GET /works`, for 5 seconds at most, and after that answer for the program of the terminal, as the spec `telling-a-terminal-the-work` says it, for 1 second at most. It waits for no round, no other request and no other program. So it ends before the 10 seconds are over after which Claude Code ends it and passes over what it printed.

#### Scenario: A server that does not answer

- **WHEN** the server takes each connection and never answers, and the hook runs with pipes as its outputs
- **THEN** it ends with 0 between 4.9 and 7 seconds after it began, and the readers of both pipes see their end while the companion runs

#### Scenario: A work that waits already

- **WHEN** the server has a work, the agent takes 8 seconds to end, and the hook runs
- **THEN** it ends with 0 before the agent ends

#### Scenario: The computer is not ready

- **WHEN** no settings of `hivemind` are there, and in another case `take` is `false`, and the hook runs
- **THEN** it ends with 0, its standard error is empty, and its standard output does not say that this session takes no work

#### Scenario: Both waits are long

- **WHEN** the companion takes 5 seconds until it holds its lock, the server never answers, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** the hook ends with 0 within 9 seconds

#### Scenario: Each of the three waits is long

- **WHEN** the companion takes 5 seconds until it holds its lock, the server answers `GET /works` 4 seconds after the request arrived with one work as `yours`, `HANJI_HOLDER` names a program that never ends, and the hook runs with `CLAUDE_CODE_SESSION_ATTENDED=1`
- **THEN** the hook ends with 0 between 7 and 9 seconds after it began, and its output holds that work
