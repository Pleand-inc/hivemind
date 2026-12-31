# telling-a-terminal-the-work

## MODIFIED Requirements

### Requirement: Every other command tells the terminal nothing

A command that the requirements above do not name runs no program of the terminal, and neither does one that they name when the server refused it, when its answer leaves open what was written, and when nothing was sent. For a command of two requests that holds for each of the two.

#### Scenario: Commands that change no work of the session

- **WHEN** S holds `move-the-button`, and `hivemind work add oil-the-lift --what "Oil it"`, `hivemind work list` and `hivemind hook show` run, and in further cases `hivemind work show`, `link`, `complete` and `fail` with the identifier of a work that was handed over and whose record is there
- **THEN** each ends as it does without `HANJI_HOLDER`, and P did not run

#### Scenario: Parts that are appended

- **WHEN** `hivemind work append move-the-button --part "Oil it"` runs while S holds `move-the-button`, and in another case while nobody holds it
- **THEN** it ends with 0, and P did not run

#### Scenario: Commands that write no work of the record

- **WHEN** S holds `move-the-button`, and `hivemind hook add`, `hivemind hook remove`, `hivemind key set`, `hivemind session list`, `hivemind session accompany` for the process of S, `hivemind session watch`, `hivemind question ask` and `hivemind question settle` for a work that was handed over, and `hivemind work take` while the server has such a work run, each in a case of its own
- **THEN** P did not run until each of them, and each agent and watcher that it started, ended

#### Scenario: Commands that did not do what they ask

- **WHEN** each of the eight commands that tell runs, in one case refused with `missing`, in others answered with 500, not answered, and given while no key is set and with an option that it does not take
- **THEN** P did not run

#### Scenario: A command of which one request did not do what it asks

- **WHEN** S runs `hivemind work note move-the-button --branch engine:feat/move --progress "Half of it"`, in another case `hivemind work release move-the-button --next "Look at the phone"`, and the server refuses the first request or answers it with 500, or does what the first asks and refuses the second or answers it with 500, each in a case of its own
- **THEN** P did not run
