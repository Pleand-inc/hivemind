## MODIFIED Requirements

### Requirement: The answer to `POST /holds` gives one work or none

The answer has the status 200 and a body in JSON with the field `work`. It is `null` when the server has no work for this computer, and otherwise an object with these fields:

| Field | Value |
| --- | --- |
| `id` | The identifier: a UUID in lower case with its four hyphens |
| `kind` | `"session"` |
| `heldForSeconds` | The seconds for which the computer holds the work, a whole number from 0 to 18446744073709551615. The computer counts them from the moment at which it sent the request |
| `asks` | What the work asks, a text that is not empty |
| `endsAfterSeconds` | The seconds after which the computer ends the session of the work, as the spec `watching-a-session` says, a whole number from 1 to 18446744073709551615. The field is missing when the session has no such time |

The computer passes over a field that this spec does not name. Of a work that the server gives once more, the time of its session stays the one that came with it first.

#### Scenario: One work

- **WHEN** the answer is `{"work":{"id":"0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11","kind":"session","heldForSeconds":300,"asks":"Move the button to the left"}}`
- **THEN** the computer starts a session for W

#### Scenario: No work

- **WHEN** the answer is `{"work":null}`
- **THEN** the computer starts no session and sends no further request

#### Scenario: Fields that the spec does not name

- **WHEN** the answer has a field `queue` beside `work`, and the work a field `title` beside `asks`
- **THEN** the computer starts a session for the work

#### Scenario: The longest and the shortest hold

- **WHEN** `heldForSeconds` is 18446744073709551615, and in another run 0
- **THEN** the computer starts a session in the first run, and in the second it takes the work, starts no session and tells `hold-too-short`

#### Scenario: The longest and the shortest time of a session

- **WHEN** `endsAfterSeconds` is 18446744073709551615, and in another run 1
- **THEN** the computer starts a session in each run

#### Scenario: A work that is given once more with another time

- **WHEN** a work came with `endsAfterSeconds` 3600, its session lives, and the server gives it once more with 60, and in another run without the field
- **THEN** the record of the work holds the time that it held before

#### Scenario: A time of a session of another form

- **WHEN** `endsAfterSeconds` is `0`, `-1`, `1.5`, `"3600"`, `null` or `18446744073709551616`, each in a run of its own
- **THEN** in each run the computer starts no session, tells no step, and holds no record of a work
