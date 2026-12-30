# Design

## Context

A session writes the record of works with nine commands, and the server answers each with the work as it is then. At each start the hook of `hivemind` reads the works of the session with `GET /works`. So `hivemind` has the request and the name of a work in hand at each moment at which a session takes one up, and no terminal learns of it.

After this unit:

1. A command of the session gets its answer, or the hook at a start gets the list, and prints what it prints today.
2. When the session is one of a person, and the environment names a program of its terminal, `hivemind` starts that program and hands it two texts.
3. It waits for the end of the program, 1 second at most, and ends as it would have ended.

What holds from before and is not opened here: the server decides who holds a work, and the computer keeps no copy of the record; no program of `hivemind` stays up when no session lives; a session of a person is known by two variables of Claude Code and an option of its process; `hivemind` depends on no terminal.

An earlier set of commands told the same terminal the same two texts. "The earlier commands" are these. "The filed design of the first unit" is `units/filed/2026-12-29-take-a-work-and-start-a-session/design.md`, and "the filed design of the telling" is `units/filed/2026-12-30-tell-a-session-its-works/design.md`.

The levels are the architecture level, for what `hivemind` and a terminal are to each other and how far a failure of the program reaches, and the code level. No sentence is written for a person to read.

What the terminal hanji promises, read in its specs on 2026-12-30, on its branch `develop` at b0d2259:

| What this unit needs | Where hanji promises it |
| --- | --- |
| The variable is there in the terminal of an agent alone, with an absolute path, and a program runs it with `tell` | `holder`, "The environment of a program is made by the holder" |
| The input is an object in JSON with `asked` and `place`, and the program ends with 0 or 1 | `holder`, "`hanji-holder tell` tells the texts of a tab" |
| A text of any length is taken | `holder`, "A text of any length can be told" |
| The first line that shows something is kept, without control characters, and 80 characters of it | `tabs`, "The first line of a text is the one that is kept", "A name holds no hidden character", "A name has at most 80 characters" |
| An empty text takes the told one away, and the text of a prompt shows again | `tabs`, "A program tells the texts of its tab", "What a program told goes before what a prompt gave" |
| A told text stays until another is told, also when the agent ended or was started again | `tabs`, "A program tells the texts of its tab" |
| The program prints nothing to its standard output, and ends within 10 seconds | `holder`, "A report says nothing to the agent that made it" |
| Neither text comes into the log | `holder`, "The log holds nothing that was typed or shown" |
| A variable from an older start still leads to the program after an update | `holder`, "A new version took over since the program started" |

So hanji has to promise nothing new.

## Decisions

### The terminal is found by `HANJI_HOLDER`, the variable that hanji gives

`hivemind` runs the program at the path in `HANJI_HOLDER` with the word `tell`. When the variable is not there, no terminal takes part.

| Way | For it | Against it |
| --- | --- | --- |
| The variable of hanji, by its name | It is there today, in each tab of an agent and nowhere else, and its use is promised in a spec. A person sets nothing up | `hivemind` holds the name of one terminal |
| A variable with a name of no product, such as `HIVEMIND_TERMINAL` | Any terminal can give it, and `hivemind` names none | No terminal gives it. Until one does nothing is shown anywhere, and a contract that nobody fulfils is not known to be the right one |
| A key of `~/.hivemind/settings.json` that names a program | A person can name a program of their own | It holds for the computer, and which terminal a session is in differs from session to session. A person has to know of it, and an older program refuses settings with a key that it does not know |
| The title of the window, by an escape sequence | Each terminal has it | A hook has no terminal to write to. Claude Code writes a sequence for a hook, by its documentation, and has no such way for a command. It sets the title itself while it works. hanji shows the prompt before a title |
| The name of the session in Claude Code, `sessionTitle` of a hook | It reaches each terminal that shows a title | By the documentation it is taken at a start alone and not after a clear, and it does what `/rename` does, so it writes over a name that the person gave |

Reason: `hivemind` depends on the terminal in neither way. It needs none, and nothing of what it does without the variable changes. The name stands in one module and one spec, and everything else speaks of the terminal of the session. The contract is small enough for others: a variable with an absolute path, one word, and two texts in JSON. A person can put a program of their own at the end of it today, and the tests do.

When a second terminal wants to take part, it either gives the same variable or comes with one of its own, which is one more name in that module. The form of a neutral name is better known then, with two terminals that need it.

`HANJI_AGENT_SECRET`, by which hanji knows the tab, is not looked at. Reason: hanji gives both variables or neither, and its program refuses a telling without the secret at once. The secret goes to the program with the rest of the environment. The earlier commands looked at both.

Rejected too: a list of the processes above the session, to find the terminal. It is a guess where the terminal can say it.

Cost: the name of one product stands in `hivemind`, and a change of that name in hanji ends the telling without a word.

### Only an absolute path counts

Reason: a path without `/` at its begin is searched in `PATH` or in the folder of the command, which can be a repository that somebody else wrote. hanji promises an absolute path.

Who can set the variable: the terminal that starts the session, the shell of the person and their settings of Claude Code. The settings of a repository can too, after the person trusted the folder, and so can the session itself in front of a command. Neither of the last two gains anything: the settings of a trusted repository can hold hooks, which are commands, and a session that can write the variable in front of a command can run the program without it. By the documentation of Claude Code a rule that allows `hivemind work` without a question does not match a command with a variable in front that it does not know as safe, so such a rule does not become one for every program.

Rejected: a look at the owner or at the rights of the file, or a list of known programs. It would stop nobody who can set the variable, and would break with each new place in which a terminal is installed.

### Told is each command after which the session holds its work

`start`, `claim`, `request`, `tick`, `untick` and `note` tell the work of their answer. These are the commands whose output begins with `Held by this session:`.

Reason: one rule in place of a list. The session is at the work that it writes about, also when it holds others, and the answer has the two texts, so nothing is asked for them. A row that an earlier telling did not reach is put right by the next command on the work, whichever it is.

The earlier commands left `note`, `tick` and `untick` out, because these change neither text. Rejected here: a session that holds two works, and one that gave a work back, would show the wrong work or none while it notes its progress on the right one.

Cost:

- Each of these commands starts one more program and looks every 20 milliseconds whether it ended, as for each program that `hivemind` runs. A command took about that much longer in a trial, with a small program and with that of hanji.
- A session that notes something on an earlier work shows the earlier one until its next command.

`open` tells nothing, because the work is for another session, and `list` reads. The commands that take an identifier belong to the session of a work, which tells no terminal.

### After `release` and `complete` two empty texts are told

They are told also when the session holds other works, and the server is not asked which.

Reason: the row can show the work that was just given up, and that is known to be wrong now. What the session goes on with is not known, also not with a list: `GET /works` does not say which of several works comes next. The next command on one of them tells it, with a `note` at the latest.

Rejected:

- To ask `GET /works` after the command and to tell the work that is left when it is one, as the earlier commands did. The row would be right a little sooner, in the case of exactly two works. It costs a second request at each end of a work, a second wait of up to 10 seconds when the server does not answer, and an exception to the promise that a command sends one request.
- To leave the finished work in the row until the next one begins. The row would name a work that is done, while the session does something else.

Cost: a session that ended one of two works shows its first prompt until it runs a command on the other one or starts again.

### A start tells one work or none, and is silent when it does not know

| What the start read | What is told | Why |
| --- | --- | --- |
| One work | That work | A resumed session runs in a tab that was told nothing, or something else |
| None, and every place was read | Two empty texts | The tab can show the work of another session, of the session before `/clear`, or one that was let go of when the person left |
| None, and a place that was not read | Nothing | Whether the session holds a work there is not known |
| Several | Nothing | Which of them the session is at is not said. After a compaction the row shows the last one told, which is as good as any guess |
| No list, or `remind` is `false` | Nothing | Nothing changed in the record, and a row that may be right would be cleared |

It does so whatever brought the start, as the filed design of the telling has it for the text of the session.

`/clear` keeps the process and the tab and brings a new id. The session before goes on holding its works at the server, and the new one holds none, so the row is cleared. hanji then shows the first prompt of the new session as soon as there is one. When a later unit has the new session take on the works of the one before, this rule tells them without a change.

A session that is resumed after its person left it holds nothing, because its works were let go of. Its row shows its first prompt until it claims one again, and that claim tells it.

Rejected:

- The first of several works. Its place in the list says nothing of the session.
- Two empty texts for several works. After a compaction a right row would be cleared.
- Nothing for no work. The row would keep the work of a session that is gone, and hanji shows a told text before each later prompt.

Cost:

- A session with several works that is resumed in a tab where another one was before leaves the row of that one until its next command.
- A session that never uses the record tells two empty texts at each start, and takes away what another program of the person told the terminal before. `remind` ends that together with the text for the session. A server that keeps no record answers 404, and then nothing is told.

### The end of a session tells nothing

A person who leaves gives the works back, so the row then names a work that nobody holds.

Reason: the row of a tab whose agent ended says what the tab was for. The next start in the tab tells what holds then. The person waits at `/exit` for the leaving already, and the hook does nothing beside it, as the spec `leaving-a-session` says.

Rejected: two empty texts after the leaving. The list would show for each ended tab a first prompt in the place of its work.

Cost: a shell that goes on in the tab without a further session keeps the row of the last work.

### Only a session that a person opened tells

A command asks what the hook asks: `CLAUDE_CODE_SESSION_ATTENDED` is `1`, or the process of the session is one of a bridge. A session that the record of a work names tells nothing also when it passes that question.

Reason: the variable of the terminal reaches programs that are not in that tab.

| Session | How it gets the variable | What it would do |
| --- | --- | --- |
| `claude -p` that a session starts from its shell | From that shell | It would put its own work into the row of the person |
| One in the background, among them those that `hivemind` starts for a work | By the filed design of the first unit, from the process that started the background service of Claude Code first, which can have been in any tab | It would write into a tab in which it does not run, or be refused with a secret of an earlier start |
| One that a companion starts with an `agent` that opens a terminal | From the companion, which has the environment of the hook that started it | The same |

A cloud session has no such terminal.

The two variables are there in a command that a session runs: the shell of a session of Claude Code 2.1.358 had `CLAUDE_CODE_SESSION_ATTENDED` with `1` and `CLAUDE_PID` with the number of its process.

When a command cannot know it, it tells nothing and says nothing. Reason: the command did what it asks, and a row is no part of that. The hook ends with 1 in that case already, for the companion.

Rejected: to take the variable out of the environment of the agent. `sessions-of-a-work` promises that the agent gets the environment as it is, and the background service would hand on the one that it has.

Cost:

- A session of a work that a person resumes at a terminal shows its first prompt, which `hivemind` wrote, and not its work.
- When `agent` opens the session of a work at a terminal, its first start can come before its record names it, as the filed design of the telling says. It then tells two empty texts to the terminal whose variable it has.
- A record that cannot be read is passed over, as `holding-work` has it for the commands. The session of such a work that a person opened at a terminal then tells as any other. To tell nothing while any record is broken would end the telling in every session of the computer until somebody takes the file away.
- A helper inside a session has the variables of that session, and its commands tell as the session does.

### The request goes out whole, on the standard input

`asked` is the request, or `what` without one, and `place` is the name. Nothing is cut and no character is taken out.

Reason: how much a row shows is a rule of the terminal, and hanji has one for every program that tells: the first line that shows something, without control characters, 80 characters of it. A second rule here would have to follow each change of the first, and cuts wrongly for a terminal that has more room. JSON carries line ends and control characters without harm, so no text of the record can end the input or become an option.

The request can hold a password or a name. On the standard input it stands in no list of processes, where each user of the computer could read an argument. The program is that of the terminal in which the person typed the same words. The earlier commands sent the texts whole for the same reasons, and left the cutting to the terminal.

At a start the texts are those of the list, which a server may have shortened with `…`. The next command on the work gives them whole.

Rejected:

- The first line alone, so that less of the text leaves `hivemind`. The program of the terminal is trusted with what the person types there, and the line would be chosen by two rules.
- The organisation beside the name. The row has room for one short text, and the name is what the commands take.

Cost: hanji keeps the first line on the disk with the tab and shows it in each window on that tab, one on another device included. The `README.md` says so.

### The program gets the environment as it is

Reason: which variables it needs to find its terminal is known to the terminal: hanji needs its secret, and under WSL the variables with which a program of Windows is started. A list of names in `hivemind` would have to follow. The program is that of the terminal, so it gets nothing that the processes around the session did not have. `hivemind` reads its key from a file and puts it into no variable, so it is not among them unless a person put it there.

The folder is `/`, as for the program that lists the sessions, so that nothing in a repository changes what the program does. Its output leads nowhere.

### `hivemind` waits for the program, 1 second at most

Each command and the hook start the program themselves, after they printed, and wait for its end. After 1 second they end it with the signal 9.

Reason for the waiting: `holding-work` promises that no command leaves a process behind, and two commands after each other would else tell in an order that nobody knows. With the waiting the later one tells later. `hivemind` has no program that stays up, and needs none here.

Reason for the second: a telling is an exchange on one computer. A small program took 5 milliseconds in the middle of 300 runs and 71 at the longest, 12 and 49 while each processor had three programs to run, and 241 at its very first start. hanji gives a told text up to a second to reach the disk, by its spec, so the telling does not have to wait for that. The hook has 10 seconds before Claude Code ends it and drops the text for the session. The companion has 2 of them and the server 5. With 1 more there are 2 left for the start of the processes. A row is not worth the reminder.

The third wait comes only after an answer, so a server that does not answer costs a start what it costs today.

SIGKILL, because a program that was left running could tell its texts after a later telling.

Rejected:

- 3 seconds, as the earlier commands had it. The three waits of the hook could then take the whole 10 seconds.
- A process that nobody waits for. It costs no time, and breaks the two things above. One that never ends would stay for each start.
- The companion as the one that tells. It lives as long as the session, but the texts are in the hands of the command, which would have to reach it, and a session through which no work is taken needs none.
- To start the program beside the request at a start. Its texts are the answer.

Cost: while a terminal hangs, or changes over to a new version, each telling costs the session 1 second, and the row stays as it was until the next one.

### A telling that failed is said to nobody

Reason: the text of a row is no part of what the session asked for, and a session that reads of a failure spends a turn on it. The next telling gives both texts and needs nothing of the one that failed, so nothing is kept and nothing is tried again.

Cost: a terminal that is never told is seen by its row alone. A person finds the cause with `echo '{}' | "$HANJI_HOLDER" tell` in a command of the session, which prints why it failed. By the spec `holder` of hanji an object without a text leaves the row as it is.

### No setting, no model and no proof

A key that turns off this alone is not added. Reason: a terminal takes part because it gives the variable, and hanji shows the words of the first prompt in the same place without this. An older program refuses settings with a key that it does not know, so a key is not free either. One can come when somebody needs it.

The telling keeps no state and changes none: each one stands for itself, and its order is that of the commands. The numbers are one constant, and the scenarios with a program that never ends show it.

## A terminal and a program of different ages

| Program | Terminal | What happens |
| --- | --- | --- |
| Before this unit | Any | Nothing is told, as before |
| With this unit | Gives no variable | Nothing is told |
| With this unit | hanji | The row shows the work |
| With this unit | One that gives the variable and whose program does not know `tell` | The program ends with an error, and nobody is told |

## Details

### The modules

| Module | What it gets |
| --- | --- |
| `terminal_of_a_session` | New. The program from the variable, that the session of a work tells nothing, the two texts from a work, from a list of works or from none, and the run of the program within its limit. It prints nothing and returns no failure |
| `command_on_the_record` | It gives, beside the text that is printed, what the terminal is told after the command: the work, no work, or nothing |
| `main` | What the terminal is told at a start is made from the list from which the text of the session is made. The hook and a command print first, and tell then |
| `hook` | Whether a person is known to have opened the session, for a command |
| `printed_work` | When a request and a `what` count as given, in one place for the output and for the telling |

`terminal_of_a_session` knows no `GET` and no command. The variable is looked at first, so that a command without a terminal reads nothing of its process.

- The input is written while the limit runs: a program that does not read holds the writer once the pipe is full, and so does a process that the program left behind with the same input. The end of the command or of the hook does not wait for the writer. Such a process is not ended: it is not one that `hivemind` started.
- A program that closes its input early is no failure of the command.
- When the output could not be written, the command and the hook end as today, and nothing is told.
- The line on the screen by which the hook tells a person what to mend comes only when the works were not read, and the terminal is then told nothing. A start brings one of the two or neither.

### The `README.md`

- A part "What the terminal is told" beside the part on the record of works: the variable, the two texts, the table of the proposal, and what hanji keeps and shows of them.
- In what leaves the computer: nothing new by `hivemind`. The part on the terminal says that hanji can show the row on another device.

## How it is to be checked

- The scenarios, with a server, sessions and programs of the test. The helper of the tests that starts a command, `in_the_environment_of_a_test`, empties the environment first. A test that hands on the environment of its shell would tell the real terminal in which it runs, so none may.
- By hand, in a tab of hanji of the version that is released then: a session starts a work with a request of two lines, and the row shows the first line and the name. After `hivemind work complete` it shows the first prompt. The session is continued in another tab while it holds a work, and that tab shows the work. After `/clear` the row is cleared.
- The same commands in another terminal, which print what they print today.
- The time of a `hivemind work note` in a tab of hanji with the variable and without it.
- Once under WSL, where the program is one of Windows: that it ends within the second.

## What the trials showed

On macOS with 10 processors, on 2026-12-30, with small shell programs of the trial in the place of the program of the terminal, started by a script in the way that this design describes. No part of `hivemind` or of hanji took part, and each case ran once unless a number stands there. This was before the build.

| What was done | What was seen |
| --- | --- |
| A program at a path with a space, a `$` and a `;` | It ran, with `tell` as its one argument, `/` as its folder and a variable of the caller, and read the JSON with a line end, quotation marks and an escape character as it was written |
| 300 tellings, one after the other | 5 milliseconds in the middle, 9 for 99 of 100, 71 for the longest |
| The same while 30 programs kept the processors at work | 12, 24 and 49 |
| The first start of a program that was just written | 241 milliseconds in one case, about 70 in two others |
| No file, a folder, a file without the right to run it | The start failed within 1 millisecond, with `ENOENT` and twice `EACCES` |
| A program that ends without reading 2 MiB | The writing failed with `EPIPE`, and the program had ended with 0 |
| A program that never ends and reads nothing of 2 MiB | It was ended after 1,002 milliseconds, twice |

After the build, on the same computer, Claude Code 2.1.358 ran at a terminal with `hivemind` and its hook, a home, a server of the record and a server in the place of the model, each of the trial. The program of the terminal was a script that wrote down what it got and handed it to `hanji-holder tell` with a folder in which no holder ran. Each case ran once.

| What was done | What was seen |
| --- | --- |
| A start without a work, then `start`, `note`, `release`, `claim` and `complete` given by the session | One telling for each, with the texts that the specs say |
| `/clear` while the session held a work | Two empty texts |
| `/exit` while it held one | No telling |
| Its resumption, after the server had let go of the work | Two empty texts |
| A resumption while it held one work, and a `note`, with a program that never ends | Both were told, and the session went on |
| `claude -p` that gives a `start` | The work was started, and nothing was told |
| `hanji-holder tell` with these texts | It read them and stopped because it reached no holder. With a number as `asked` it stopped at the input |
| 21 times `note`, while the processors were at work | In the middle 19 milliseconds without the variable, 43 with a program that does nothing, and 41 with `hanji-holder`, which ends at once without the secret of a tab |

## The questions of the design levels

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `terminal_of_a_session` gets a work, no work or nothing, and an environment. It gives nothing back | "What the program gets", "A program that cannot be started" |
| Code | Are different reasons to change kept apart? | What the terminal is told is decided where the answer of the server is read, and how it is told in the new module | "Several works", "What the program gets" |
| Code | Are external values kept apart? | The variable is read once into a program or none | "No path, and paths that are not absolute" |
| Code | Does success also hold on the combined path? | The three waits of the hook stay below the 10 seconds together | "Each of the three waits is long" |
| Architecture | Who owns the data and the rules? | The server owns the works and their texts. The terminal owns which tab it is and what it shows of a text. `hivemind` owns which work is told | "Lines, control characters and length", "A command on an earlier work" |
| Architecture | Do the dependencies point in the intended direction? | One module knows the variable, the word and the two names of values. The terminal knows nothing of `hivemind`, and the server nothing of a terminal | "No path, and paths that are not absolute" |
| Architecture | What is compatible? | The table under "A terminal and a program of different ages". No request, no setting and no output changes | "No path, and paths that are not absolute" |
| Architecture | How far does a partial failure reach? | To the row. The command and the start end as they would have ended, at most 1 second later | "A program that prints and fails", "A program that does not end" |
| Architecture | Is something of its own put right in silence? | No. The terminal cuts by its own rule a text that is meant to be whole | "Lines, control characters and length" |

## Risks

- The two variables and the option by which a session of a person is known are in no documentation. The hook has that risk already, and the telling now hangs on it too. When they go, the rows are no longer told, and nothing else breaks.
- Two commands of one session at the same moment, such as those of two helpers, tell in the order in which their programs come through.
- A session that uses the earlier commands and `hivemind` side by side has two programs that tell one terminal, and the row shows what came last.

## Not verified

- No telling reached a holder of hanji, no row of a tab was seen, and how long its program takes with a holder was not measured. What stands here of it was read in its specs and in the code of its command `tell`.
- That a session in the background has the variables of the tab that started the background service follows from a trial of the first unit with other variables. It was not tried with these.
- What Claude Code does with `terminalSequence` and `sessionTitle`, and with a variable in front of an allowed command, stands in its documentation of 2026-12-30 and was not tried.
- Nothing was tried on Linux or under WSL. A program of Windows that is started from there is slower, and by how much is not known.
- How often a session holds several works at once was not counted.

## Scenario review

One run searched 15 requirements with 35 scenarios. It returned 46 clauses, 8 of them shown in part and none without any scenario, and 3 behaviors.

Ended: 2026-12-29T22:28:55Z

Cut:

- `telling-a-terminal-the-work`, "A telling runs the program that `HANJI_HOLDER` names": the sentence on the key was split off into "The program of the terminal is not given the key", because how the program is run and what it must not have are two behaviors
- "A start that does not say which one work it is tells the terminal nothing": the sentence on one work beside a place that was not read went to "At a start the terminal is told what the session holds", because it tells a work. Its half of the scenario became "One work beside a place that was not read" there, and the rest is "No work, and a place that was not read"
- `hook-of-claude-code`, "The hook does not hold the session back": left whole, with each scenario of the main spec under its name

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The work of the answer is told "whichever other works the session holds", for the five commands beside `note` | | "Each of the six commands" runs while the session holds another work |
| No work is told "also when the session holds other works", for `release` | | "One of several works" has a case with `release` |
| "A command that the requirements above do not name runs no program of the terminal", for the commands that write no work of the record | | "Commands that write no work of the record" |
| "It does so whatever brought the start", for a session that holds nothing | | "No work" |
| "Each text is given with each character that it has in the answer", for `what`, and at a start | | "Lines, control characters and length" names both |
| The outputs are the same "whatever the program does", for a program that was ended | | "A program that does not end" compares them |
| It is ended "with the signal 9" | | The program of "A program that does not end" passes over the signals 1, 2 and 15 |
| Without the variable a command prints, stays for 1 second and ends | "`hivemind` runs no program for one and waits for none" | "No path, and paths that are not absolute" has a limit of time |
| The writing of the input goes on while a process that the program left behind holds that input open | "It goes on then also when the input was not read, and when another process still has that input open" | "A process that the program leaves behind" |

Asked:

- none

Dropped:

- The hook waits for the program "for 1 second at most", in the spec `hook-of-claude-code`: "A program that does not end" of the spec `telling-a-terminal-the-work` shows it for the hook, with a limit of 2 seconds
- A session of a work at which a person sits tells its terminal while the record of that work cannot be read: `holding-work` says "A record that cannot be read is passed over", and the decision "Only a session that a person opened tells" names what it costs

Not searched: the scenarios "Commands that write no work of the record", "No work" and "A process that the program leaves behind", the cases that the table names in the other scenarios, and the two sentences of the table.
