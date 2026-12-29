# Design

## Context

The commands of `hivemind work` know one kind of work: one that the computer took from the server with `take`. Its identifier is a UUID, its record is a file on the computer, and its steps wait there until the server took them.

After this unit a work that a session begins itself goes on in this way:

1. A session that a person opened runs `hivemind work start move-the-button --what "Move the button to the left"`.
2. The command reads `CLAUDE_CODE_SESSION_ID`, the settings and the key, and sends one request. The server writes its record and answers with the work.
3. The command prints the work, or why it was refused, or that nothing is known.
4. The session notes how far it is, on which branch, and what is left, each with one request.
5. It ends the work with `hivemind work complete move-the-button`, or gives it back with `hivemind work release`.

What holds from before and is not opened here: the computer asks outward only, over HTTPS with its key; what decides is on the server and in its database, and the program asks, tells and prints; no program of `hivemind` stays up when no session lives.

There is a server whose record is written today by another set of commands: `start`, `open`, `claim`, `note`, `request`, `tick`, `untick`, `release`, `close`, `take` and `list`. The rules of who holds a work stand in functions of its database, which stay as they are. The decisions below say what becomes of each word of that set. "The earlier commands" are these.

## Decisions

### This unit begins, notes, shows and ends a work, and a second one brings the request of a person and taking over

In this unit: `start`, `open`, `claim`, `note`, `release`, `complete` with a name, and `list`.

Reason: with these a session goes from the begin of a work to its end, and another session sees it and can go on with what was released. They share one form of request and one form of answer. What is left out needs things of its own.

The next unit, `keep-the-request-of-a-work`:

- `--request <text>` and `--part <text>` at `start` and `open`, `hivemind work request`, `tick` and `untick`: what a person asked for, in their words, with its parts and the marks for those that are done. `list` and `show` give them.
- `hivemind work claim <name> --said <words>`: takes over a work that another session holds, when a person asked for it in these words. The computer looks for the words in what the person wrote in this session, and sends them only when it found them. That needs the reading of the transcript of Claude Code, which `hivemind` does not have yet.

Rejected:

- All of it in one unit. It has two more kinds of value, a list with numbers, and a reader of transcripts.
- `list` in the second unit. A command whose answer was lost sends the session to `list`.
- To leave `open` out, because another session can `start` the work itself. A session would have no way to write down what it leaves for others.

Cost: until the second unit a work that a dead session holds cannot be taken over with `hivemind`, and the request of a person stands in `--what` at most. A person who uses the earlier commands has a reason to change over only after both units.

### Seven commands, with one word for one thing

| Earlier command or option | In `hivemind` | Why it is there, and why it changes |
| --- | --- | --- |
| `start <name> --what` | `start <name> --what`, which has to be given | Others see what is being worked on. A work without `--what` says nothing to them |
| `open <name> --what` | `open <name> --what`, the same | What is left becomes a work that somebody can find |
| `claim <name>` | `claim <name>` | One session at a time does a work |
| `note --step` | `note --progress` | How far the work is. A step is something else in `hivemind`: what the server is told of a work that was handed over |
| `note --waits`, `--next` | the same | Why nothing moves, and where the next session goes on |
| `note --branch <repository>:<branch>`, `--pr` | the same | Which work a branch and a pull request belong to |
| `release --next` | the same | Gives the work to whoever comes next |
| `close` | `complete` | The word is there already for the end of a work as done |
| `take --said` | `claim --said`, in the next unit | `take` has a meaning already |
| `request`, `tick`, `untick`, `--request`, `--part` | the same, in the next unit | |
| `list` | `list` without the folders that belong to no work | See below |
| `--organisation`, `--without-organisation` | the same at the six commands that write, and left out at `list` | A person can work for several organisations on one computer. `list` shows the works of all of them. See below |

### `complete` ends a work of either kind

What follows it says which work is meant. A UUID in lower case with its four hyphens is an identifier, and the command tells the step `work-completed` as before. Anything of the form of a name goes to the record.

Reason: a session ends a work because it did it, and has one word for that. A name was an error at `complete` before, so nothing that worked before changes its meaning. The form decides, so no command looks a word up in two places, and `hivemind` takes no name that has the form of an identifier.

Rejected:

- `close` beside `complete`. Two words for one thing, and a session that uses the wrong one for its work is refused for no reason that it could see.
- `close` for both. The text of the start tells the sessions that run now to say `complete`, and `hivemind` is installed.
- That a name wins when a work of that name is there. A work could then be named so that it hides one that was handed over.

Cost: one command keeps what it could not send when it gets an identifier, and keeps nothing when it gets a name. Both say in their line whether it has to be run again.

### `release` and `fail` stay two things, and so do `note --pr` and `link`

`fail` tells the person who handed the work over that it was not done. `release` says that another session goes on, and what with. The record has no state for a work that failed. Rejected: `fail` with a name as another word for `release`. The word would promise a mark in the record that is not there.

`link` hands over the address of a pull request, which a person opens on the web. `--pr` writes a number to a branch, so that the record can say to which work a branch belongs. Rejected: `link <name> <address>` in place of `--pr`. The server would have to find the repository and the number in an address, whose form differs between code hosts, and would not learn the branch.

`fail` and `link` say to a name with which commands the session does what it wants. Before, they said that the computer holds no such work, which a session that holds it in the record would take for a loss.

### `take` keeps its meaning, and taking over is a `claim`

`hivemind work take` takes a work from the server and starts a session. Rejected: `take <name>` for taking over. One word would start a session without a word after it, and would move a work into this session with one.

A claim is the asking for a work that is there. That somebody holds it is what the server refuses, and the words of the person are what lifts the refusal. So the option belongs to `claim`.

### A session that `hivemind` started has the identifier of its work as its name

The server holds a work W that was handed over under the identifier W, and hears of it by steps and heartbeats that name W. Each command from that session names W as its session too. For a session that a person opened it is the id of Claude Code.

Reason: the server then knows one holder for one session. What the session begins beside W is held by the same name whose heartbeats arrive. Until W ended, a heartbeat is a sign of the session, so its other works in the place of W count as held by one that is alive. The server needs to learn no second name and no tie between two.

The command finds W by the id that the record of W keeps for its session. `claude --bg` prints the first eight characters of the id of its session, and the list of sessions gives them with the process. In one trial with Claude Code 2.1.358 they were the part before the first hyphen of the `CLAUDE_CODE_SESSION_ID` that a hook of that session got.

Rejected:

- The id of Claude Code for each session. The record would have two holders for one session. The session could not note its own work, and what it begins beside it would look silent while its heartbeats arrive.
- Both names in each request. Each server would have to keep the tie.
- To find W by the number of the process. The process of a session is replaced after it was killed, and until the watcher sees that, the command would act for a stranger.
- A variable that `hivemind` gives the agent. Whether a session in the background gets the variables of the program that started it was not tried, and a session that a person opens again would lack it.

Cost: a session whose id the computer could not read, or whose record is broken, acts under its own id, and is refused what W holds. After `/clear` in such a session the same holds. Both show as `not-holder`, and not as a success.

A heartbeat is no sign any more after `work-completed`, `work-failed` or `session-ended`, and a server can count it in the place of W alone. So a session that completed W and goes on with another work, and one that holds a work of another organisation beside W, look `silent` some time after their last command, as a session does that a person opened.

### How the commands fit with a work that was handed over

| What the session of W does | What happens |
| --- | --- |
| `complete W`, `fail W`, `link W` | A step, as before |
| `list` | Shows W among its works, under the name that the server gave it in the record |
| `note` with that name | Writes how W stands, as for each other work |
| `release` or `complete` with that name | Refused with `handed-over`. The line gives `complete W` and `fail W` |
| `start`, `claim` of another work | Holds it beside W |
| `complete W`, and then a command for another work | Still acts as W, so that the works that it began before stay its own. Its commands are its only sign from then on |

Reason for the refusal: an end that goes past the steps leaves a computer that later tells `session-ended` for a work that is done, and a person on the web who never sees that it was completed. The server knows that the work was handed over, and the computer does not know the names.

Rejected: that the commands of the record take W as well as a name. A work would have two words that mean it, and each command would have to say what it does with a work that has steps.

Cost: the end of the session of W is told as a step of W alone, and only when it told no end before. Other works that it holds stay held, as with a session that a person closes.

### Each computer has a default organisation at the server, and each work can name another one

A server can keep the works of each organisation apart, and works of no organisation beside them. Who may read a work depends on that place. The earlier commands chose it by an option, by a note on the computer on where the work was begun, and else by what the person had set when signing in on that computer. The note and the sign-in go away. The default stands at the server, with the key of the computer, and the option stays.

| Command | Without an option | With `--organisation <organisation>` or `--without-organisation` |
| --- | --- | --- |
| `start`, `open`, `claim` | The default of the computer | That place |
| `note`, `release`, `complete` | The work of that name that this session holds, in whatever place. Two of them are refused with `held-twice`, which gives the option for each | That place |
| `list` | All places of the person | Takes no option |

Reason for the default at the server: a person mostly works for one organisation on a computer, and a session that forgets an option should land there. The key was made by a person who is signed in at the server, and there the default can be shown and changed. A copy on each computer could differ from it.

Reason for the option: one computer can hold the work of a company and that of another organisation. The folder does not say which it is, because sessions for both begin in one folder.

Reason for the other three without an option: the session has begun or claimed the work and has said the place once. A note that had to say it again would go to the wrong place each time that the session forgets it. The answer to a name that the session holds nowhere comes from any place that has the name, so that a second `release` after a lost answer still hears `not-held` and not `missing`.

The option keeps its earlier spelling, because sessions and people know it. It takes the name, and the identifier that the server has for the organisation, because a person can belong to two of one name. `ambiguous-organisation` gives the identifiers.

An organisation that does not exist and one to which the person does not belong are refused with one word, `unknown-organisation`. Two words would tell anybody with a key which organisations there are. The default is refused in the same way when the person has left it. Going on to another place would show the words of a session to people for whom they are not meant.

The answer to a command names the organisation, and `hivemind` counts it as a yes only when it is the one of the option. A server that passes over the field without knowing it would else write a work into its one place, and the session would take it for one of the organisation. The line `without an organisation` in the entry of a work is there for the same reason: a session has to see that `claim` needs `--without-organisation` when the default is an organisation.

A server that has no organisations refuses each one that is named and takes `--without-organisation` as nothing said, so the same words of a session work at both kinds of server as far as they can. Its answers have no field, and no entry has a line on it.

Rejected:

- A key of the settings, or a note on where a work was begun. The server knows both, and a copy on the computer can be older.
- That `note`, `release` and `complete` go to the default as well. Each command on a work of another organisation would need the option.
- That the first of two works of one name is meant. Its end would be written to the wrong one, and an end is not taken back.
- That `claim` looks in all places. The same name can stand for two works, and the session would hold one that nobody meant.
- An option at `list`. A session that has a work in another place would have to know that before it asks.
- A list that fails as a whole when one place cannot be read. A fault at one organisation would hide the works of all others. A session must not read out of a list with a gap that nobody does a thing, so the command names each place that is missing, writes `none that was read` where it would else write `none`, and ends with 1.

Cost:

- A session decides with the option who can read its words. The person does not see it before the server has them.
- A `start` that is given again without the option that it had begins a second work of that name in the default. The line on a lost answer says to use the same words, and each answer shows the organisation.
- `list` can end with 1 and print works all the same. A script that reads its output has to look at both.
- `list` shows the works of all organisations of a person to a session that works for one of them.

### A session believes only the answer to its own command

| What came back | What the command says | Ends with |
| --- | --- | --- |
| 200 with the work that was asked for, in the state that the command leads to, held by this session or by nobody as the command wants it, and of the organisation that the command named | The work | 0 |
| 409 with a word | That nothing was written, and why | 1 |
| Anything else, and nothing | That it is not known whether the record was written, and that the session is not to count on it | 1 |

Reason: a session goes on with a work because it holds it. An answer that was lost, a page of a proxy with the status 200 and an answer that belongs to another request must not look like a yes. The name, the state, the session and the organisation in the answer make that sure.

A command is sent once and never kept for later, unlike a step. A step tells what happened and stays true. A claim that arrives an hour later takes a work for a session that went on without it.

The session gives the command again. What that does when the first one was written after all:

| Command | Given again |
| --- | --- |
| `start`, `claim`, `note`, `complete` | The same answer as the first time |
| `open` | `exists`: the work is there |
| `release` | `not-held`, or `not-holder` when another session claimed it: this session does not hold it |

For the last two the line says that this command wrote nothing, and what the record holds. Each says the truth, so the server need not tell a repeated request from a new one. Rejected: an identifier for each command, under which the server keeps its answer. It helps only `open` and `release`, whose refusal says what the session needs to know.

One case is left. A `release` that the computer gave up, and that takes effect at the server only after the session claimed the work again, takes it away behind the back of the session. The server sees when a request arrived and not when the computer began it. The one that is built gives a command up 8 seconds after its arrival and undoes it, so a request that needed more than 2 seconds to arrive can still take effect after the computer gave it up. The time in which that can happen is the few seconds by which the arrival was late. A session can also lose a work rightly after its last command, when somebody takes it over. In both cases the next command is refused with `not-holder` or `not-held`.

Cost:

- 10 seconds is the time for each request of `hivemind`, and a server whose database sleeps can need longer for the first one. The session then has to give the command twice. A longer time for these commands was rejected, because the rule stands for all requests and a session waits for its command.
- A server can refuse a command without a word, by a status alone. The one that is built answers a body above 131,072 bytes with 413 and a number of a pull request above 2,147,483,647 with 400. The line then gives the status and says that nothing is known, although nothing was written, and the same words fail again.

### A note writes what it names, and an empty text is a value

`--waits ""` says that the work waits for nothing any more, and `release --next ""` that nothing is left to say. The record keeps the empty text in the place of the one before, and `hivemind` prints no line for an empty text, so an entry looks as if the value had never been written. The word after an option is its value, also when it begins with a hyphen, because a list of what is left often does.

Rejected: that a word which looks like an option is never a value. A text such as `- look at the phone` would be refused, and the session would have to find another spelling.

Cost: `note <name> --next --waits` writes `--waits` as what comes next. The command prints the work, so the session sees it. A branch that was noted by mistake stays with its work until the work is done, because the record has no way to take one away.

### Refusals come with 409, a missing work among them

Reason: a server that has no record of works answers 404 to a path that it does not know. A 404 for a work that is missing would look the same, and the session would begin a work that is there.

Rejected: the form of RFC 9457 for errors, with an address for each kind. A word of a fixed list is what a failed start has already, and a computer looks no address up. A word that `hivemind` does not know is printed, so a server can refuse for a reason of its own. The word alone makes the refusal. A holder or a list of organisations beside it that cannot be read is left out of the line, because the session needs to know first that it does not hold the work.

The line gives an option with the name of an organisation in quotes where a shell needs them. A session copies such a line, and a name such as `Lifts & Sons` would run a second command.

### Each command has its path, and the word of the path is the word of the command

`POST /works/<name>/claim` and its five neighbors, and `GET /works?session=<session>`.

Reason: the paths of a work are under `/works/` already. A name never has the form of an identifier, so the path says which of the two is meant. A person who writes a server reads one list of words for the commands and for the paths.

Rejected:

- `POST /works` for `start`. It would be the one command with the name in its body. A server that has another use for that path, as the one that is there today, would have to tell the two apart.
- Paths that name things, such as `/works/<name>/holder` with `PUT` and `DELETE`. `release` carries a text, and a `DELETE` with a body is one that servers may refuse.
- One path for all commands with the word in the body. A log of requests would not say what was asked.
- The session as a header. A server would look for it in two places, as the steps have what they say in the body.

### Each command is the sign that its session was there

The server writes the sign of a session when a command of it arrives, with the computer that the key names. The request holds nothing else for that.

Reason: a work whose holder never gave a sign looks silent to others from its first minute. This is the smallest thing that changes it: no process, no file, and no further request.

Rejected:

- The sign that comes again and again while the session lives. It needs a process beside each session that a person opened. That is a unit of its own.
- Nothing. A session that began a work a moment ago would look like one that died.
- The time of the last work in the request. It is the time at which the request arrives.

Cost: a session that works for an hour without a command looks silent in the lists of others, by what the server counts as long. No server takes a work from such a session by itself through this unit, but another session or a person can read it as dead. `GET /works` is no sign: a request that reads changes nothing.

### `list` prints what the server gives, in groups that the server made

Reason: the server decides what a session may see of the work of another one. A computer that sorted the works itself would need the whole names of the other sessions, and with such a name one could act for that session.

- The entry has one form for all works. A value that is not there has no line. Rejected: one line for each work. What is left of a work is often several sentences.
- Without a session the command asks without one, so that a person at a terminal can look. The other commands have nobody who would hold a work there.
- The folders of the computer that belong to no work are left out. The earlier list compared all working folders of a set of repositories with the branches of the works. `hivemind` knows no such set, and a person has `git worktree list`.
- Each text is printed in one line without control characters. The words in the record come from other sessions, and a line that looks like one of `hivemind` could tell a session that it holds something.

### No model and no proof

A model of Quint shows what can happen when several things act in turn. In this unit a command is one request without a state on the computer, and who holds a work is decided in one transaction of the server's database. What is left is the order of two requests of one session, which the table above goes through.

A proof with `cargo-anneal` is for a function of numbers and choices whose every value counts. Whether an answer counts as a yes is the comparison of four texts, and the scenarios break each one alone.

Rejected: a model of the server. It would show the rules of a program that is not in this repository.

## Details

### The modules

| Module | What it has |
| --- | --- |
| `name_of_a_work` | The form of a name, and that an identifier is none |
| `session_of_a_command` | `CLAUDE_CODE_SESSION_ID`, and the look through the records of the computer |
| `record_of_works` | The six commands and the list as requests, and the reading of their answers |
| `printed_work` | The groups, the entry of a work, the line of a holder, and an organisation as the option that names it |
| `one_line` | The making of a text safe for one line, taken from what `hivemind work show` does, and used there too |
| `words_on_the_record` | The options of the commands, the words that each of them takes, and what they ask of the record |
| `command_on_the_record` | Each command from its words to its end, with what it says when it fails. The name `hold` is taken: that module has the time for which a work belongs to the computer |

`requests` keeps the sending: the time, the certificate, the proxy, the redirect and the limit of an answer have one place for all requests.

### What the code decides where the specs leave it open

- The words are read first, then the form of the name, then the session, then the settings and the key. A command with several faults names the first of them. Each later one needs more of the computer.
- When the folder with the records of the works is there and cannot be listed, a command and `list` send nothing and end with 1. A record that cannot be read is one work, and is passed over. A folder that cannot be read can hide the work of this session, and the command would act under a name that holds nothing.
- The text of `--organisation` in a line of `hivemind` is made safe for one line like a text of the record. The line has to stay one.
- An entry whose name has the form of an identifier counts as an entry of the list. The form of a name in `GET /works` does not forbid it, and to count the whole list as unreadable would hide every other work.

### Which specs and requirements meet the unit `answer-a-question-on-the-web`

This unit is written on top of that one, which is filed. The Purpose and the requirements of `requests-to-the-server` did not change while it was built.

| Requirement or part | That unit | This unit |
| --- | --- | --- |
| Purpose of `requests-to-the-server` | Wrote it anew, with the questions | Writes it anew with the text of that unit, the record beside it, and wider sentences on a work and on a session |
| "Each request carries the key of the computer" | Says that a `GET` has no body and no `Content-Type` | Does not change it. `GET /works` follows the sentence as that unit leaves it, and breaks the one that stands before it |
| "`Retry-After` holds back the open sessions alone" | Renames it to "`Retry-After` of a work or of a step holds back the open sessions alone" | Does not change it. The requirement "`Retry-After` of the record changes no pause" stands beside it |
| "The computer gives a request up after 10 seconds", "The computer follows no redirect", "The computer uses no proxy of its environment", "The computer speaks only to a server whose certificate its system trusts" | Not changed | Not changed. They hold for the new requests, and a requirement of this unit shows it |
| `hook-of-claude-code`, `sessions-of-a-work`, `settings-of-a-computer`, `questions-of-a-session` | Changes them | Does not change them |
| `steps-of-a-session` | Does not change it | Changes the Purpose and one requirement |

The text that starts a session is not changed. It tells the session of W how W ends, and that is still so.

## What the server has to have

For a person who builds a server. The spec `requests-to-the-server` has the forms. This is what stands behind them.

One server has these requests. It was built after the 11 points and follows them but for these:

- It keeps no works by organisation. It answers each command that names one with `unknown-organisation`, takes `null` as nothing said, and gives no `organisation`, no `notRead`, no `ambiguous-organisation` and no `held-twice`. So nothing of point 4 but the tie from the key to the person and to the computer is there.
- It gives a command and a list up 8 seconds after they arrived, and answers then with 500.
- It keeps an empty text as an empty text.
- A work that was handed over is in its record once a computer got it. Before that no list has it, and a claim is refused with `missing`. After a start that failed it is in `free`, and a session can claim it. That is its answer to point 11.

1. Seven addresses that let a computer in by its key alone: `POST` at `/works/<name>/start`, `/open`, `/claim`, `/note`, `/release` and `/complete`, and `GET` at `/works`. When a guard stands before all addresses, it has to let these through.
2. Each command calls the one function of the record that has its rule, once and in one transaction, and no rule is written a second time: a new work that is held, a new work that is open, a claim, a note, a release and an end as done. The list needs the reading of all works that are not done, with the last sign of each holder. The part of the server that answers needs the right to call each of them.
3. The words of the refusals: "nobody holds it" is `not-held`. A name or a branch that the record refuses for its form is a refusal with a word of the server's own, such as `bad-name`. `hivemind` prints it as it prints each word that it does not know.
4. The tie from the key to the person, to the computer by the name that others see, and to the default of the computer: one organisation of the person, or none. A key that has no default set begins its works in the place without an organisation. A way for the person to see and change the default.
   - The organisations of the person at the moment of the request, by name and by identifier, for a command that names one and for the default.
   - For `note`, `release` and `complete` without an organisation: a look for the work that the session holds in every place of the person, and when there is none, for one that it completed and for one of that name. A place that cannot be read there gives another status than 200 and 409, because `missing` would not be known.
   - For `GET /works`: the works of every place of the person, each with the text that names its organisation, or `null`, and in `notRead` the places that could not be read within the time.
   - The words `unknown-organisation`, `ambiguous-organisation` with the identifiers, and `held-twice` with the places.
5. The holder: the session of the request as it is. When it is the identifier of a work that this computer got, it is the holder under which the steps and the heartbeats of that work are kept. A session belongs to the computer of its first command, or to the one that got its work. A command that names it with the key of another computer is refused with `session-of-another-computer`, and a list for it has nothing in `yours`.
6. The sign of the session with each command, also with one that is refused, with the computer of the key and the time of the request. A command that is refused with `session-of-another-computer` gives none, because it would move the session to the wrong computer. The sign of W keeps the kind that its heartbeats give it.
7. `handed-over` for `release` and `complete` of the work that was handed over to the session of the request.
8. `yours`, `others` and `free` for the list. `others` with the first eight characters of the session, and without `progress`, `waits` and `next` when a session asks and the server keeps to what the earlier list did. Whether a call without a session gets them is the server's choice.
9. An answer within the 10 seconds that the computer waits, counted from before the arrival, also when a database slept and when the works of several organisations stand in several databases, and an end of a transaction that did not come that far.
10. An answer to `GET /works` below 1,000,000 bytes, with several hundred works that nobody holds. The texts of a work can be shortened there, with `…` at their end. A `claim` gives them whole.
11. A decision on a work that was handed over and that no computer has started yet: whether `free` gives it, and whether a session can claim it while a computer can still get it.

## How it is to be checked

- The scenarios, against a server of the test, with `CLAUDE_CODE_SESSION_ID` set by the test and every other variable of Claude Code taken out of the environment.
- `hivemind work start`, `note`, `list` and `complete` once from a session of Claude Code that a person opened and once from one that `hivemind` started, against a server of the test. The server has to get the id of the first, and the identifier of the work of the second.
- The seven commands against the server that keeps a record. Before that no release holds them.

## Risks

- The id that `claude --bg` prints can get another form. A session that was started for a work then acts under its own id and is refused its own work. The second step above finds it.
- Another program can take `CLAUDE_CODE_SESSION_ID` over into a process that outlives the session. Its commands act for a session that is gone.
- A text that a session writes into the record can hold a secret or a path of the computer. `hivemind` does not look for one. The section of the `README.md` says who can read it.

## Not verified

- No command was run against a server that keeps a record. What stands here of the one that has these requests was read in its code and in its spec.
- That the id which `claude --bg` prints is the part of `CLAUDE_CODE_SESSION_ID` before its first hyphen was seen on macOS, in one run each: in the environment of a hook, and in that of a command that a session in the background ran. It was not seen on Linux, in a session that was resumed, or in a command of a subagent of a session in the background.
- That a command of a subagent has the id of the session that started it was seen in one subagent.
- Whether `CLAUDE_CODE_SESSION_ID` changes in a command that runs on while its session gets `/clear` was not tried.
- How long the answer to `GET /works` takes with several hundred works was not measured, and neither was that of a server that has to ask several databases for one request.

## Scenario review

30 requirements and 59 scenarios were searched. The run returned 172 clauses, 53 of them not shown or shown in part, and 7 behaviors.

Ended: 2026-12-29T06:29:15Z

Cut:

- `requests-to-the-server`, "The computer writes the record with `POST /works/<name>/<command>`": split. The fields of a note are the requirement "A note holds the values that the session gave", because they state another behavior than the paths.
- `requests-to-the-server`, "The computer sends a command once": split. That the common rules on a request hold for the record is the requirement "The rules on a request hold for the record", with its scenarios on a proxy, a redirect, a certificate and the addresses.
- `requests-to-the-server`, scenario "No answer": reworded. The case of an answer without its body moved into the new scenario "An answer that does not come", which also has the list and one byte in each second.
- `requests-to-the-server`, scenario "The key" of "The rules on a request hold for the record": written, because no scenario showed the headers of a command.
- `holding-work`, "The commands hold no other work of the computer up": split into "The commands need no more of the settings than the server" and "The commands and a run wait for each other in nothing", because they are two behaviors.
- `holding-work`, scenario "The taking is off": reworded to all seven commands.
- `holding-work`, scenario "A command of this spec is at work": written, because the case stood in the scenario of the other direction.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A text that begins with a hyphen is taken for a missing value | "The word after an option is its value, also when it begins with a hyphen", new | "One value, an empty one and one that begins with a hyphen" |
| `release` with an empty text leaves the field out | "also an empty one" in the row of `release`, new | "A note and an empty text", and the scenario above |
| A second `open` or `release` after a lost answer says that nothing was written | "says that this command wrote nothing", reworded, and the sentence on both in the Purpose of `requests-to-the-server`, new | "A command that finds what it wrote before" |
| `open` with the name of a work that this session holds takes it from the session | The row `exists`, reworded | "Each word". What the server decides has no scenario here |
| A word of the table for another command counts as no refusal | "A word of the table is a refusal also when its row does not name the command", new | "A word of another command" |
| A second branch takes the place of the first | "A branch is added to those of the work" in the Purpose of `requests-to-the-server`, new | None: the server does it |
| `note` with some of its options, and no question at the keyboard for each command | | "One value, an empty one and one that begins with a hyphen", "Nobody at the terminal" |
| The options, the doubled options and the missing values of `start`, `open`, `note` and `release`, and a word too many | | "The same faults at the other commands" |
| What `complete` does with a word that is no name | The requirement "The name of a work has one form", reworded | "A work that is not here" of `steps-of-a-session` |
| That a word is the identifier of a work that was handed over, and `link` | | "The identifier of a work" |
| The session that the variable gives, and values in upper case and without hyphens | | "The session of a person", "No session" |
| `open`, `release`, `complete` and `list` in a session that `hivemind` started, and `list` with two records | | "The session of a work", "Two records of one session" |
| The entry after `open`, `note`, `release` and `complete` | | "The line of each command" |
| "That the work was handed over to this session", "that the session is not to count on it", the empty standard output without settings, "it is not known which this session holds" | | "A work that was handed over", "Each kind of failure", "Something is missing", "No list" |
| A file outside `~/.hivemind`, and a process of another program | | "What a command leaves behind" |
| The works of `free`, the order of the answer, and `none` in the other groups | | "Works in each group", "Works that nobody holds alone" |
| A holder with its state or its time alone, and a work without `what` | | "Values that are missing" |
| The other line ends, a tab, and the name of a work as a text | | "The other line ends, a tab and other control characters". The name has a form since the second search |
| The path of `note` | | "A note and an empty text" |
| Something else of the computer than the three examples | | "What the server learns", with the account and the operating system |
| Values that are `null` or empty, and `pullRequest` as `null` | | "Values that the record does not hold" |
| The wrong state for `start`, `open`, `note` and `complete` | | "The state of another command" |
| A digit in a word of a refusal | | "A word that the spec does not name" |
| The values of an entry other than `next` | | "A work with every value" |
| That `link` and `fail` take the identifier of a work that was handed over | | "The name of a work" of `steps-of-a-session` |

Seven clauses said what the server does with its record: that a refusal changes nothing, that an empty text takes the place of a value, that a value which is not named stays, that a branch keeps its number, that a work which is done is in no list, that `yours` is empty without a session, and that no session gets the whole name of another one. A test of the computer cannot show them. They stand in the Purpose of `requests-to-the-server` now, with the other duties of a server.

Asked:

- none

Dropped:

- `free` gives a work that was handed over and not started, and a session claims it: the proposal leaves to the server what it keeps and how it decides. The section "What the server has to have" names it.
- "`list` prints the works": shown by "Works in each group".
- The form of a name, and that it never is an identifier, in the path: shown by "Names", "Words that are no name" and "The identifier of a work" of `holding-work`.
- "holds the session and what the session gave": shown by "Each command" and "A note with every field".
- "and after none": shown by "Each kind of failure" of `holding-work`.
- The key in `GET /works`: shown by "A session asks".
- "`hivemind work complete` takes the name of a work": shown by "A work from its begin to its end" of `holding-work`.

Not searched: the 12 scenarios and the sentences that this review added, and the scenarios that it reworded.

### The second search, on the organisation of a work

A second run searched the 11 requirements that the options on the organisation added or changed, and no other. It returned 92 clauses, 27 of them not shown or shown in part, and 4 behaviors. The requirements were these:

- of `holding-work`: "Six commands write the record and one reads it", "Two options say of which organisation a work is", "Words that cannot be read send nothing", "A command that the server refused says why and what the session can do", "Without a clear answer a command says that nothing is known", "The entry of a work gives each value that the server gave", "Each value of the record stands in one line"
- of `requests-to-the-server`: "A command says of which organisation a work is", "The answer to a command gives the work as the record then holds it", "The server refuses a command with 409 and a word", "The answer to `GET /works` gives the works in three groups"

Ended: 2026-12-29T06:38:56Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The name of an organisation stands in an option without quotes, and a shell reads a part of it as a command | "gives the text so that a POSIX shell reads it as one word", new | "An organisation whose name is no word of a shell" |
| A lost answer to `complete` does not say that nothing was kept | "that `hivemind` keeps nothing of it for later", new | "Each command without an answer" |
| A clear refusal with a broken field beside it counts as no clear answer | "The word alone decides", new | "A field of another form beside the word" |
| The name of a work that looks like a line of the entry before it | The form of `name` in "The answer to `GET /works` gives the works in three groups", new | "Another form" |
| Values that begin with a hyphen or look like an option, and an empty `--progress` | | "Values that look like options" |
| The identifier of an organisation | | "An identifier", "An organisation, none, and nothing said", "Works of several organisations" |
| "looks at no folder, file or variable for it" | | "A folder, a file and a variable that name an organisation" |
| Each option at each fault, and texts that are not UTF-8 | | "Each option at each fault" |
| One line, an empty output and nothing written for `handed-over` | | "A work that was handed over" |
| What each command but `claim` says without a clear answer | | "Each command without an answer" |
| The other control characters | | "The other line ends, a tab and other control characters" |
| A wrong name, session or state at each command | | "One wrong value at each command" |
| Texts and a number that are there | | "Values that the record holds" |
| Texts of a holder of another length and form, and an answer of exactly 1,000,000 bytes | "The computer takes each text of a holder as it is", new | "Texts of a holder that are of another form, and the largest answer" |

Asked:

- none

Dropped:

- A server that answers with the works of some organisations and says nothing of the rest: the Purpose of `requests-to-the-server` forbids it, and has it name them in `notRead`. A test of the computer cannot show that it does.
- When a server gives which word of a refusal, and which work it puts into which list: what the server does, which a test of the computer cannot show.
- "`list` prints the works": shown by "Works in each group". That the six commands take the two options: shown by "Each command with each option".
- Another status and a body of another form after a command: shown by "Another status" and "A body of another form".
- That the computer reads `holder`, `work` and `organisations` beside a word: shown by "Each refusal" and "Refusals that speak of an organisation" of `holding-work`.
- That `start` of a work that this session holds is no refusal: shown by "A work that this session began before" of `holding-work`, as far as the computer has a part in it.

Not searched: the 10 scenarios and the sentences that this second sorting added, and the scenarios that it reworded.

### The reading of the list with a gap

Ended: 2026-12-29T06:48:22Z

That a list names the places which could not be read, and does not fail as a whole, came after the second search. It added "A list that lacks a place says which" to `holding-work`, and `notRead` to "The answer to `GET /works` gives the works in three groups". Both were read once, with no run beside it, and got three scenarios: "Two places are missing", "The name of a place that looks like the output" and "Places that were not read". No other clause of what was added was without one.

### The reading of the session of another computer

Ended: 2026-12-29T08:09:01Z

The word `session-of-another-computer` came after the second search, as a row in "The server refuses a command with 409 and a word" and one in "A command that the server refused says why and what the session can do". Both were read once, with no run beside it: the behavior is that of each other word, and the line is new. "Each word" shows the first row, and "A session that the record ties to another computer", new, shows the second. That a heartbeat is a sign until the end of its work, that a server ties a session to a computer, and that it can shorten the texts of a list are duties of the server in the Purpose of `requests-to-the-server`. A test of the computer cannot show them.
