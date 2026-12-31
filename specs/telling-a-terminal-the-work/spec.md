# telling-a-terminal-the-work

## Purpose

States when `hivemind` tells the terminal of a session which work the session is at, so that the terminal can show it, such as in the row of a tab, how it tells it, and what becomes of a telling that fails.

A terminal takes part when each program that runs in it has the variable `HANJI_HOLDER` with the absolute path of a program that takes the texts of a telling for that terminal. The terminal hanji gives this variable to the agent in each of its tabs. Which tab a telling is for, and what is shown of its texts, is known to that program and the terminal alone. `hivemind` works the same in a terminal that takes no part.

The commands of `hivemind work` that take a name, and what they print, are those of the spec `holding-work`. The hook at a start of a session, `hivemind hook run`, and the works that it reads for the session are those of the specs `hook-of-claude-code` and `telling-a-session-its-works`, and the end of a session is that of the spec `leaving-a-session`. A work, its name, its request, `what`, the groups `yours` and `free` and `notRead` are those of the spec `requests-to-the-server`. A session that a person opened is one for which the hook starts a companion, or finds one there. The record that the computer keeps of a work names a session as the spec `holding-work` says it.

A terminal is told a work when the program gets the texts of that work, and told that there is no work when it gets two empty texts.

In the scenarios the settings are complete, a key is set, the server is one that the test starts, S is the session `f06b9564-ce5c-4a33-83f4-94fa9bf3be6f`, which a person opened at a terminal, whose id is `CLAUDE_CODE_SESSION_ID` and which no record names, and `HANJI_HOLDER` is the path of P, a program of the test that writes down its arguments, its standard input, its environment and its folder and then ends with 0, unless a scenario says otherwise. The server does what each request of a command asks and answers with the work as the request leaves it, and the `DELETE` of a `release` with 204, unless a scenario says otherwise. Where a scenario compares two outputs of the hook, the time at which it read the works is left out of both.

## Requirements

### Requirement: A command after which the session holds its work tells the terminal that work

After a `start`, `claim`, `request`, `tick`, `untick` or `note` that did what it asks, `hivemind` tells the terminal the work of the answer, whichever other works the session holds.

#### Scenario: Each of the six commands

- **WHEN** S holds `oil-the-lift` already, and runs `hivemind work start move-the-button --what "Move the button"`, `claim`, `request` with `--request "Move it"`, `tick` and `untick` with the number 1, and `note` with `--next "Look at the phone"` for that work, each answered with the request `Move it`
- **THEN** P ran once after each of them and got `Move it` as `asked` and `move-the-button` as `place`, and the server got one request of each command

#### Scenario: A command on an earlier work

- **WHEN** S holds `oil-the-lift` and `move-the-button`, whose requests are `Oil it` and `Move it`, and runs `hivemind work note move-the-button --progress "Half of it"` and then `hivemind work note oil-the-lift --waits "oil"`
- **THEN** the terminal is told `Move it` with `move-the-button`, and then `Oil it` with `oil-the-lift`

#### Scenario: A start of a work that the session holds already

- **WHEN** S holds `move-the-button` with the request `Move it`, runs `hivemind work start move-the-button --what x --request "Move it down"`, and the server answers with the work as it was
- **THEN** the terminal is told `Move it` with `move-the-button`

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

### Requirement: At a start the terminal is told what the session holds

When the hook read the works of the session at a start, and the answer gives one work as `yours`, `hivemind` tells the terminal that work, also when `notRead` names a place. When the session holds none, and every place was read, it tells the terminal that there is no work. It does so whatever brought the start, and from the answer of which it makes the text for the session, without a further request.

#### Scenario: One work

- **WHEN** the answer to `GET /works` gives `move-the-button` with the request `Move it` as `yours`, one work as `others` and one as `free`, and the hook runs for S with `startup`, `resume`, `clear`, `compact`, `fork` and a word that no documentation names as `source` in its input, each in a case of its own
- **THEN** P ran once each time and got `Move it` as `asked` and `move-the-button` as `place`, and the server got one `GET /works` each time

#### Scenario: No work

- **WHEN** the answer gives nothing as `yours`, one work as `others` and one as `free`, and the hook runs for S with each of these six words as `source`, each in a case of its own
- **THEN** P ran once each time and got two empty texts, and the server got one `GET /works` each time

#### Scenario: The session after `/clear`

- **WHEN** S holds `move-the-button`, the terminal was told that work, and the hook runs for the same process with `clear` as `source`, with another id in `CLAUDE_CODE_SESSION_ID` and an answer without a work in `yours`
- **THEN** P got two empty texts

#### Scenario: A session whose works were let go of

- **WHEN** S is resumed, and the answer gives nothing as `yours` and `move-the-button` with `"wasYours":true` as `free`
- **THEN** P got two empty texts

#### Scenario: One work beside a place that was not read

- **WHEN** the answer gives `move-the-button` as `yours` and `["Acme"]` as `notRead`, and the hook runs for S
- **THEN** the terminal is told `move-the-button`

### Requirement: A start that does not say which one work it is tells the terminal nothing

At a start `hivemind` runs no program of the terminal when the answer gives several works as `yours`, when it gives none while `notRead` names a place, when the works were not read, and while `remind` is `false`. The terminal then goes on with what it was told before.

#### Scenario: Several works

- **WHEN** the answer gives two works as `yours`, and the hook runs for S
- **THEN** P did not run, and the text for the session names both works

#### Scenario: No work, and a place that was not read

- **WHEN** the answer has nothing as `yours` and `["Acme"]` as `notRead`, and the hook runs for S
- **THEN** P did not run

#### Scenario: Works that were not read

- **WHEN** nothing listens at the address, in other cases the server sends nothing, answers with 401 and with 200 and `{}`, there is no settings file, and `remind` is `false`, and the hook runs for S
- **THEN** P did not run

### Requirement: The end of a session tells the terminal nothing

At a `SessionEnd` the hook runs no program of the terminal, whatever its reason is.

#### Scenario: A person leaves, and other ends

- **WHEN** S holds `move-the-button`, and the hook runs with `{"hook_event_name":"SessionEnd","reason":"prompt_input_exit"}` as its input, and in other cases with `clear` and `other` as `reason`
- **THEN** P did not run

### Requirement: A telling gives what was asked and the name of the work

A telling of a work gives two texts: `asked`, which is the request of the work, or `what` when the answer gives no request, or an empty text when it gives neither, and `place`, which is the name of the work. A request and a `what` that the answer has as an empty text count as not given. Each text is given with each character that it has in the answer.

#### Scenario: What the answer gives

- **WHEN** `move-the-button` has the request `Move it` and `Move the button` as `what`, in other cases `null`, an empty text and no field as `request` beside that `what`, and in a further one neither, and the terminal is told the work after `hivemind work note move-the-button --next x`, and in as many more cases at a start
- **THEN** `asked` is `Move it` in the first case, `Move the button` in the next three and empty in the last, and `place` is `move-the-button` each time

#### Scenario: Lines, control characters and length

- **WHEN** the request is a line feed, `Move "it" \ now`, a carriage return, U+2028, the byte `1B`, `[2K`, a zero character, an emoji and `a` 300,000 times, in another case there is no request and `what` is this text, and the terminal is told the work after `hivemind work note move-the-button --next x`, and in as many more cases at a start
- **THEN** `asked` is that text with each of these characters, each time

### Requirement: A telling runs the program that `HANJI_HOLDER` names

A telling starts the program at the path in `HANJI_HOLDER` once, without a shell and in the folder `/`. The program gets the word `tell` as its only argument, and on its standard input one object in JSON with the texts `asked` and `place` and nothing else, after which the input ends. It has the environment of the command or the hook that tells, and no other variable.

#### Scenario: What the program gets

- **WHEN** the environment of S has `KEPT` with `as-it-was` and `HANJI_AGENT_SECRET` with `s3cret`, and `hivemind work claim move-the-button` runs in `/srv/projects` and is answered with the request `Move it`, and in another case the hook runs for S, which holds that work
- **THEN** P ran once with `tell` as its only argument and in the folder `/`, its standard input was one object in JSON with the fields `asked` and `place` alone and ended, and its environment has each variable of the command or of the hook with its value and no other but `__CF_USER_TEXT_ENCODING`, which macOS adds

#### Scenario: A path that a shell would read otherwise

- **WHEN** the path of P holds a space, a `$`, a `;` and a `'`, and a terminal is told
- **THEN** P ran

### Requirement: The program of the terminal is not given the key

`hivemind` puts the key into no argument, no variable of the environment, no input and no open file that the program of the terminal gets.

#### Scenario: What the program has

- **WHEN** the key is `k-3f9a`, no person put it into the environment, P writes down its arguments, its environment, its input and what its open files hold, and `hivemind work claim move-the-button` runs, and in another case the hook for S, which holds that work
- **THEN** `k-3f9a` stands in none of them

### Requirement: Without an absolute path in `HANJI_HOLDER` nothing is run for a terminal

When `HANJI_HOLDER` is not set, is empty or holds a path that does not begin with `/`, no terminal takes part, and `hivemind` runs no program for one and waits for none.

#### Scenario: No path, and paths that are not absolute

- **WHEN** `HANJI_HOLDER` is not set, in other cases is empty, `P`, `./P` and `folder/P`, while P lies in the folder of the command, in `folder` in it and in a folder of `PATH`, and each of the eight commands that tell runs for a work, and the hook for S, which holds one work
- **THEN** P did not run, each command and the hook print the same as with an absolute path and end with the same status, the server gets the same requests, and each ends less than 1 second after the answer of the server

### Requirement: Only a session that a person opened tells its terminal

`hivemind` runs no program of the terminal in a session that no person opened, in one with `CLAUDE_CODE_REMOTE` as `true`, in one that the record of a work names, also when a person sits in front of it, and when it cannot know whether a person opened the session. A command then prints what it prints in each other session, and ends with the same status.

#### Scenario: Sessions of nobody, of the cloud and of a work

- **WHEN** `CLAUDE_CODE_SESSION_ATTENDED` is `0` for a process without the argument `--sdk-url`, in another case `CLAUDE_CODE_REMOTE` is `true`, and in a third the record of a work names S, each with `hivemind work claim move-the-button`, `hivemind work release move-the-button` and a run of the hook while the server gives one work as `yours`
- **THEN** P did not run, and each command ends with 0 and prints the work

#### Scenario: Variables that do not say it

- **WHEN** `hivemind work claim move-the-button` runs without `CLAUDE_CODE_SESSION_ATTENDED`, in other cases with `yes` in it, without `CLAUDE_PID` and with the number of no process in it
- **THEN** each ends with 0 and prints the work, its standard error is empty, and P did not run

#### Scenario: A session through a bridge

- **WHEN** `CLAUDE_CODE_SESSION_ATTENDED` is `0` for a process with the argument `--sdk-url`, `hivemind work claim move-the-button` runs, and in another case the hook, for the session that holds that work
- **THEN** the terminal is told `move-the-button` each time

### Requirement: What becomes of a telling changes nothing of the command and of the hook

Whatever the program does, and also when it cannot be started, the command and the hook print the same to their standard output and their standard error as without a terminal, and end with the same status. What the program prints is dropped, and a telling that failed is not tried again.

#### Scenario: A program that cannot be started

- **WHEN** `HANJI_HOLDER` names a file that is not there, a folder and a file that may not be run, each in a case of its own, and `hivemind work claim move-the-button` runs, and the hook for S, which holds one work
- **THEN** the standard output, the standard error and the status of each are those of the same run without `HANJI_HOLDER`

#### Scenario: A program that prints and fails

- **WHEN** the program writes a line to its standard output and one to its standard error and ends with 1, and in another case is ended by a signal, and the same command and the hook run
- **THEN** the standard output, the standard error and the status of each are those of the same run without `HANJI_HOLDER`, and the program ran once for each

#### Scenario: A program that does not read its input

- **WHEN** the request has 900,000 characters, the program ends with 0 without reading its input, and the same command and the hook run
- **THEN** the standard output, the standard error and the status of each are those of the same run without `HANJI_HOLDER`

### Requirement: A telling holds the command and the hook back for at most 1 second

`hivemind` waits until the program has ended. When it has not ended 1 second after its start, `hivemind` ends it with the signal 9 and goes on. It goes on then also when the input was not read, and when another process still has that input open.

#### Scenario: A program that ends in time

- **WHEN** the program ends 0.5 seconds after its start, and `hivemind work claim move-the-button` runs, and in another case the hook for S, which holds one work
- **THEN** each ends after the program ended

#### Scenario: A program that does not end

- **WHEN** the program never ends and passes over the signals 1, 2 and 15, in one case after it read its input, and in another without reading it while the request has 900,000 characters, and the same command and the hook run, each answered by the server and the companion at once
- **THEN** each ends between 1 and 2 seconds after the start of the program, with the standard output, the standard error and the status of the same run without `HANJI_HOLDER`, and that process is not there after it

#### Scenario: A process that the program leaves behind

- **WHEN** the program starts a process that has the same standard input, does not read it and lives for 5 seconds, the program itself ends at once, and in another case never ends, the request has 900,000 characters, and the same command and the hook run
- **THEN** each ends less than 2 seconds after the start of the program

### Requirement: The output comes before the telling

A command and the hook write their output before `hivemind` starts the program of the terminal.

#### Scenario: What was printed when the program began

- **WHEN** the program writes down what the command has printed at that moment, and `hivemind work claim move-the-button` runs, and in another case the hook for S, which holds one work
- **THEN** it wrote down the whole output of the command, and of the hook
