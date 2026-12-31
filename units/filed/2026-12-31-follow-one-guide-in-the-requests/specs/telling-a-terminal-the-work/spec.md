# telling-a-terminal-the-work

## Purpose

States when `hivemind` tells the terminal of a session which work the session is at, so that the terminal can show it, such as in the row of a tab, how it tells it, and what becomes of a telling that fails.

A terminal takes part when each program that runs in it has the variable `HANJI_HOLDER` with the absolute path of a program that takes the texts of a telling for that terminal. The terminal hanji gives this variable to the agent in each of its tabs. Which tab a telling is for, and what is shown of its texts, is known to that program and the terminal alone. `hivemind` works the same in a terminal that takes no part.

The commands of `hivemind work` that take a name, and what they print, are those of the spec `holding-work`. The hook at a start of a session, `hivemind hook run`, and the works that it reads for the session are those of the specs `hook-of-claude-code` and `telling-a-session-its-works`, and the end of a session is that of the spec `leaving-a-session`. A work, its name, its request, `what`, the groups `yours` and `free` and `notRead` are those of the spec `requests-to-the-server`. A session that a person opened is one for which the hook starts a companion, or finds one there. The record that the computer keeps of a work names a session as the spec `holding-work` says it.

A terminal is told a work when the program gets the texts of that work, and told that there is no work when it gets two empty texts.

In the scenarios the settings are complete, a key is set, the server is one that the test starts, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened at a terminal, whose id is `CLAUDE_CODE_SESSION_ID` and which no record names, and `HANJI_HOLDER` is the path of P, a program of the test that writes down its arguments, its standard input, its environment and its folder and then ends with 0, unless a scenario says otherwise. The server does what each request of a command asks and answers with the work as the request leaves it, and the `DELETE` of a `release` with 204, unless a scenario says otherwise. Where a scenario compares two outputs of the hook, the time at which it read the works is left out of both.

## MODIFIED Requirements

### Requirement: A command that gives a work back or ends it tells the terminal that there is no work

After a `release` or a `complete` that did what it asks, `hivemind` tells the terminal that there is no work, also when the session holds other works. It asks the server for nothing to do so.

#### Scenario: The only work

- **WHEN** S holds `move-the-button` alone and runs `hivemind work release move-the-button`, and in another case `hivemind work complete move-the-button`
- **THEN** P ran once and got two empty texts, and the server got one request

#### Scenario: A work that is given back with what comes next

- **WHEN** S holds `move-the-button` alone and runs `hivemind work release move-the-button --next "Look at the phone"`
- **THEN** P ran once and got two empty texts, and the server got the two requests of the command alone

#### Scenario: One of several works

- **WHEN** S holds `oil-the-lift` and `move-the-button`, runs `hivemind work complete move-the-button`, in another case `hivemind work release move-the-button`, and then `hivemind work note oil-the-lift --waits "oil"`
- **THEN** in each case the terminal is told that there is no work after the first and `oil-the-lift` after the second, and the server got these two requests alone

#### Scenario: A work that the session did not hold

- **WHEN** S holds `oil-the-lift`, another session holds `move-the-button`, and S runs `hivemind work release move-the-button`
- **THEN** P ran once and got two empty texts

### Requirement: Every other command tells the terminal nothing

A command that the requirements above do not name runs no program of the terminal, and neither does one that they name when the server refused it, when its answer leaves open what was written, and when nothing was sent. For a command of two requests that holds for each of the two.

#### Scenario: Commands that change no work of the session

- **WHEN** S holds `move-the-button`, and `hivemind work open oil-the-lift --what "Oil it"`, `hivemind work list` and `hivemind hook show` run, and in further cases `hivemind work show`, `link`, `complete` and `fail` with the identifier of a work that was handed over and whose record is there
- **THEN** each ends as it does without `HANJI_HOLDER`, and P did not run

#### Scenario: Commands that write no work of the record

- **WHEN** S holds `move-the-button`, and `hivemind hook add`, `hivemind hook remove`, `hivemind key set`, `hivemind session list`, `hivemind session accompany` for the process of S, `hivemind session watch`, `hivemind question ask` and `hivemind question settle` for a work that was handed over, and `hivemind work take` while the server has such a work run, each in a case of its own
- **THEN** P did not run until each of them, and each agent and watcher that it started, ended

#### Scenario: Commands that did not do what they ask

- **WHEN** each of the eight commands that tell runs, in one case refused with `missing`, in others answered with 500, not answered, and given while no key is set and with an option that it does not take
- **THEN** P did not run

#### Scenario: A command of which one request did not do what it asks

- **WHEN** S runs `hivemind work note move-the-button --branch engine:feat/move --progress "Half of it"`, in another case `hivemind work release move-the-button --next "Look at the phone"`, and the server refuses the first request or answers it with 500, or does what the first asks and refuses the second or answers it with 500, each in a case of its own
- **THEN** P did not run
