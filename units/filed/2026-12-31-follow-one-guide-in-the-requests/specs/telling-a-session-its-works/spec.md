# telling-a-session-its-works

## MODIFIED Requirements

### Requirement: The telling writes nothing

The hook sends the record no command, and keeps nothing of the answer and nothing of the telling on the computer.

#### Scenario: What a telling leaves

- **WHEN** `take` is `false`, S holds `move-the-button` with the request `Move it`, and the hook runs, and in another case runs with `remind` as `false`
- **THEN** the server gets `GET /works` and no request with another method in the first case, no file in the folder that `HOME` names and in the one for temporary files holds `move-the-button` or `Move it`, and these two folders hold files of the same names in both cases

### Requirement: The hook claims no work for the session

The hook sends no `claim` for a work that was let go of. The session, or whoever talks with it, decides whether it goes on with that work.

#### Scenario: A start after a leaving

- **WHEN** the answer gives a work that was let go of, and the hook runs with `resume`, `startup` and `compact` as `source`, each in a case of its own
- **THEN** the server gets `GET /works` and no request at a path that names a work
