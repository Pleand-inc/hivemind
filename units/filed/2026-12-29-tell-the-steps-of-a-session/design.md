# Design

## Context

`hivemind work take` takes one work, starts a session for it, and tells the server `session-started` or `start-failed`. The record of the work holds `id`, `asks`, `state` and `told`. The agent has ended by then, and the session goes on by itself. Nothing connects `hivemind` to it but the text of the start and the record.

One work goes on in this way:

1. The session opens a pull request and runs `hivemind work link <identifier> <address>`.
2. The command looks at the address, waits until no run and no other command is at work, reads the record, and writes the step into it.
3. It reads the settings and the key, and sends each step of the work that waits, in their order.
4. It writes into the record what the server answered, and ends.
5. The session runs `hivemind work complete <identifier>`, or `hivemind work fail <identifier>`, which goes the same way.

## Decisions

### The session tells a step with a command, and the command sends it

Reason: the key stays with `hivemind`, and the text of the start is the one place that tells a session what to run. The web shows the step at once.

Rejected:

- A request that the session sends itself. The key would have to be in the session.
- A command that writes the step down and leaves the sending to the next `hivemind work take`. The process that reads the key would not run below the session. Until a program stays up, the web would show a pull request only when somebody runs the next take, which can be a day later.

Cost: a process that reads the key runs below the session. The session runs as the person and could read the file of the key before, so it gains nothing that it did not have. An agent whose commands cannot reach the network or cannot write into `~/.hivemind` tells no step: without the network the step waits for the next run, and without the writing the command says that it kept nothing.

### Three commands: `link`, `complete`, `fail`

Each takes the place after `hivemind work` that `take` and `show` have.

Reason: `complete` and `fail` are the words with which the [command line of Temporal](https://docs.temporal.io/cli/activity) lets an outside program tell the end of an activity, and `completed` and `failed` are two of the ends of a task in the [protocol A2A](https://a2a-protocol.org/latest/specification/) between agents. `link` is the word of [GitHub](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue) for tying a pull request to the issue that it works on.

Rejected:

- One command `hivemind work tell <identifier> <step>`. The words of the interface with the server would be the words that a session types, and the address would be an argument of one step alone.
- `finish` and `give-up`. No guide that was read has them, and `start-failed` already uses the word `failed` for the start.
- `open` for the pull request. The command opens none.

### The steps are `pull-request-opened`, `work-completed` and `work-failed`

Reason: they have the form of `session-started` and `start-failed`, a thing and what happened to it. `opened` is the word of the event with which GitHub tells of a new pull request.

Rejected: `completed` and `failed` alone. Beside `start-failed` a reader would not see what failed.

### A work ends as completed or as failed, and no reason goes with it

`work-completed` says that the session did what the work asks, with a pull request or without one, since a work can ask for an answer only. `work-failed` says that the session ends the work without having done it.

Reason: the address of a pull request is the one text of a session that goes to the server. A reason in the words of the session would be a second one, and it could hold a path, a name or a piece of a file.

Rejected: a reason from a fixed list, as `start-failed` has. The program knows why a start failed. Why a work failed is a judgment of the session, and no list was found whose words a person on the web could act on.

Cost: the person on the web sees that a work failed and has to open the session on the computer to see why. The step is an object, so a later unit can give it the field `reason`, and the unit that brings a question to the person can carry the words.

### The end is the last step

After an end the computer refuses the other end and a pull request that is new.

Reason: a server can close a work when it hears the end, and two ends would contradict each other. A2A also lets nothing follow a state in which a task ended. A work that is to be done again gets a new identifier.

Rejected:

- The last end counts. A server that acted on the first one would have to take it back.
- A pull request is taken after the end. The web would show a work that ended and goes on.

Cost: a session that tells the end first and the pull request after it leaves the web without the address. The text of the start says "at the very end" for that. A session that failed, and that a person then helped to go on, cannot tell that it completed the work.

### A work can have several pull requests

Each address is a step of its own, in the order in which the session told them.

Reason: a work can touch two repositories, and a session can close its first pull request and open another. The computer does not know which one counts, and the person can see that at the code host.

Rejected: one address for a work, with the second refused or in the place of the first. The one that is refused or replaced can be the one that waits for the person.

### A step told twice is one step, and the command says so with 0

Reason: a session that is not sure whether a command worked runs it again, and it has nothing to put right. The computer compares the addresses letter for letter, so two spellings of one address are two steps.

When another step of the work waits, the command sends that one, and its status says whether one still waits. Reason: the session is there and the server may be back, and the next run can be far away.

Rejected: to end with 1. An agent takes a status other than 0 as a fault and starts to look for it.

### A word too many is an error

`hivemind work complete` with an address, or `hivemind work fail` with a reason, tells nothing and ends with 2, as each wrong command line does.

Reason: the session would else believe that its address or its reason reached the web, and after the end the address can no longer be told.

### A step that waits ends the command with 1

The line says that the step is kept, that `hivemind` tells it later, and that the command need not be run again.

Reason: `hivemind work take` ends with 1 too when the server did not take its step, and the command did not do what it is for. The line keeps the session from trying again and again.

Rejected: to end with 0, because the step is safe. A person who tries the setting of a new computer would take a wrong key for a right one.

### Steps are sent in their order, and one that waits holds the later ones back

Reason: a server that hears the end before the pull request would have to keep a closed work open. The computer knows the order, so the server need not find it out.

Rejected: a number with each step. The server would have to wait for the numbers that are missing.

Cost: a server that fails for one step alone also holds back the later steps of that work, as it holds back all new work already.

A step that got 404 or 409 is given up by itself. The next step of the work is sent all the same, because the server alone knows whether the work is one of this computer again.

### A command tells the steps of its own work, and a run tells all

Reason: the session waits for its command, and the steps of another work can cost 10 seconds each. The next run tells them before it asks for a work. For the same reason a command reads no record but that of its work, so a broken record of another work does not stop it. A run looks at each record, and it stops there as before.

### A run ends at the first step that still waits

Reason: a server that did not take one step mostly takes none, and each further step could cost 10 seconds. The run asks for no work then in any case.

Rejected: to go on with the steps of the other works. It would help only when the server fails for one step alone.

Cost: a server that fails for one step alone also holds back the waiting steps of other works. Their sessions still tell their own steps.

### A command works while the taking is off

Reason: `take` says whether the computer takes new work. The session of an earlier work still runs then, and the person on the web waits for its end.

A run sends nothing while the taking is off, as before. A step that waits then is sent by the next command of its work, or by a run after the taking was turned on again.

Rejected: a run that tells the steps that wait and asks for no work. The person turned the taking off, and the first unit promises that a run sends no request then.

### Which works have steps

| The record of the work | What a command does |
| --- | --- |
| There is none | Refuses, as `hivemind work show` does |
| The start ended with `session-started` | Takes the step |
| The start ended with `outcome-unknown`, or was interrupted | Takes the step, after `start-failed` with `outcome-unknown` was told |
| The start failed with another reason | Refuses: no session was started |

Reason: a session that is called unknown can prove by its step that it runs, and the person wants its pull request. After the other reasons the server was told that no session runs, and it may have given the work a new identifier.

Rejected: to tell `session-started` for a session of which the start is unknown, once it tells a step. The server would hear two different ends of one start.

Cost: an agent that ended with another status than 0 and left a session behind all the same cannot tell its steps.

### The address of a pull request is `https://<host>/<path>/<number>`

| What is refused | Why |
| --- | --- |
| A user before the host | Git keeps passwords and tokens there, and a session can copy the address of a remote |
| A query and a fragment | They can hold a token or a text, and no code host needs one to show a pull request |
| Another scheme than `https` | `file:` and a path name a folder of the computer, `javascript:` would run in a web that makes a link of it |
| A host without a dot, one that ends with `.local` or `.localhost`, and an IP address | They name a computer in the network of the person, and the person on the web could not open them |
| A last part that is no number | The address of a repository, of a branch, of a tab of the pull request, and `…/pull/new/<branch>`, which GitHub prints after a push, are easy to take for it |
| More than 2,000 characters, and a character that RFC 3986 does not allow | A text is no address |

Reason: the pull requests of GitHub, GitLab, Bitbucket, Gitea and Gerrit all have an address that ends with their number, so one rule serves them, and it names no product. It is written from what their addresses look like, and only the tests hold it.

Rejected:

- Any address with `https`. A mistake of the session, such as the address of a branch, would reach the web as a pull request.
- A list of the words before the number, such as `pull` and `merge_requests`. A code host that is not on the list would need a new version of the program.
- A setting with the code hosts of the person. It would be one more value to set before the first pull request is shown.
- A question to the code host whether the pull request exists. `hivemind` would send a request to an address that a session gives it.

Cost: the path can still hold any words, such as the name of the account that owns the repository. The form keeps mistakes out, and it is no wall against a session that wants to send something: a session can reach the network by itself. A code host that is reached by an IP address or by a name without a dot cannot be told.

The command does not repeat an address that it refuses. Reason: what is refused for its user can hold a password, and `hivemind key set` treats its input in the same way.

### A step is on the disk before it is sent

Reason: a command can be killed at any point, also by the agent that runs it. A step that was sent and not written down would be sent a second time by nobody, and a different end could follow it.

A step is kept also when the settings or the key are at fault. Reason: the session is gone when the person has put them right.

An answer that cannot be written into the record counts as none, and the command ends with 1. Reason: the step stands in the record as one that waits, so it is sent again in any case, and the server counts it once. The line names the file that the person has to look at.

Rejected: to end with 0, because the server took the step. A disk that takes no record any more would go unnoticed until a run stops at it.

### A run and the commands take turns

One lock of the operating system lies around each change of a record together with the sending of its steps. A run holds it from before its first request until its end, and a command for as long as it works. Each waits for it up to 60 seconds. The lock that keeps a second run out stays a lock of its own.

Reason: both read a record, send a step and write the record again. Without turns the later writing would take away a step that the other one kept. While a run starts the agent, the record says `starting`, and a session that is quick would tell its end before its start is told.

60 seconds are enough for a run in which no step waits: 10 for its question, 30 for the agent and 10 for its step. The tool with which Claude Code runs a command ends it after 120 seconds unless the session asks for more, so a command that waited for 60 has time left for its requests.

Rejected:

- One lock for both. A run that starts while a command is at work would say that another run is at work, and end.
- A lock for each work. A session would not wait for the start of another work. Each work would leave a file more, a run would hold two locks at once, and the wait costs nobody anything: the session is at its end.
- A file for each step, which needs no turns to be written. The order and the sending need them all the same.

What only waits for the lock holds nothing, so nothing waits for it. The order in which several get the lock is not promised. A session that runs two commands at the same time can see `complete` go first, and `link` then says that the work ended.

After 60 seconds a command keeps nothing. Reason: it may not change a record without its turn. Its line asks to run it again, and that is the one case in which the session has something to do.

Cost: a run in which several steps wait at a slow server can hold the lock for longer than 60 seconds. An agent that runs a command for its own work before it ended waits for the run, which waits for the agent. The run ends the agent after 30 seconds then and tells `outcome-unknown`. Such an agent does not start a session and end, as the spec `sessions-of-a-work` asks.

### The text of the start names the commands

They stand after the sentence on the pull request, each with the full path of the program and the identifier.

Reason: the text has the most force of all that `hivemind` can say to a session, and it is there before the session reads what somebody wrote on the web. A session has no other way to know the commands.

The address stands in words, "as one more word", and not as `<address>`. Reason: a shell reads `<` as a redirect when a session takes the command over as it is.

Rejected: the commands in the output of `hivemind work show`. That output says of itself that it approves nothing, and its lines are the words of the web.

Cost: the text is three times as long as before. Whether sessions follow it was not tried.

### The interface has a place for the later units

| Later unit | Its place |
| --- | --- |
| A question of a session, and its answer | A further word for `step`, and the body of the answer to a step, of which the computer reads nothing today |
| A word on why a work failed | A field beside `step` |
| The renewal of a hold | A further path under the address |
| A program that stays up | It calls what `hivemind work take` calls, which tells each step that waits first |

A server takes a step whose name it does not know with a status from 200 to 299. Reason: a computer whose program is newer than its server would else send the step again and again, and take no work.

### The text of a work stays on the computer after its end

Reason: a person can go on with the session after its end, and `hivemind work show` then still says what was asked. The record itself has to stay, because an identifier is started once.

Cost: what a work asked stays in `~/.hivemind/works/` until a later unit removes it.

## Details

### The record

The record gets the field `steps`, a list in the order in which the session told them. A record without it has none.

```json
{
  "id": "0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11",
  "asks": "Move the button to the left",
  "state": "started",
  "told": true,
  "steps": [
    { "step": "pull-request-opened", "address": "https://code.example/ada/engine/pull/12", "told": true },
    { "step": "work-completed", "told": false }
  ]
}
```

- `state` and `told` stay as they are: they hold how the start ended, and whether the server answered that step.
- `told` of a step is true when the server took it or refused it with 404 or 409. It becomes false for all steps when the server gives the work once more, before the first of them is sent.
- A record with an unknown word for `step`, an address that has not the form, or a step after an end is one that cannot be read. A run refuses it as it refuses any broken record, and so do the commands and `hivemind work show`.
- A program of the version before passes over `steps` when it reads a record, and leaves it out when it writes the record again.

### The states of a work on the computer

| State | Goes to |
| --- | --- |
| The start is not told | The start is told |
| Under way: no end in `steps` | Under way with one more pull request, completed, failed |
| Completed, failed | None |

### The modules

| Module | What it gets |
| --- | --- |
| A new one for the commands | Which works have steps, what is kept, and how a command ends |
| The one of the address of a pull request, new | The form of the address. It reads the address with the parser of `http`, as the settings do, and adds the rules that the parser does not have |
| The one of the steps of a work, new | Their order: whether a step is new, was told or waits, that none comes after the end, and which one is the next |
| The record | The list of steps, and the step of the start before it |
| The requests | The bodies of the three steps. The sending stays as it is |
| The telling of what waits | One function that the run and the commands call |
| The folder of `hivemind` | A lock that is waited for |

The lock is the file `~/.hivemind/telling.lock`.

## What the model shows

The unit brings a second model, `models/telling.qnt`: one work, one run at a time, two commands, a server, and one record. It begins while a run waits for the agent and the session is there already. Its steps are: a command or a run gets its turn, reads the record, writes a step, sends the first one that waits, gets the answer, writes that answer down, and stops at any point. One that gets no answer, that is killed or that waited too long for its turn stops in the same way. A request that was given up can still arrive.

Reason: two programs now write one record, and each can be killed between the disk and the network. The states in which that goes wrong are few and hard to find by hand. The model of the taking stays as it is: it ends where a session was started.

| Promise | What breaks it when it is turned off |
| --- | --- |
| `hearsInOrder`: when the server hears a step for the first time, it has answered each step before it | A later step is sent while an earlier one waits |
| `endsOnce`: the server never hears both ends | The end is sent before it is on the disk |
| `losesNoStep`: a step that a command kept is in the record until the server answered it | The run and the commands take no turns |

Each safeguard is a constant, as in `models/taking.qnt`, and a run for each ends in the broken state. Two further runs go to the told end, the second after a command stopped while its request was under way.

The search takes two addresses of pull requests and both ends, and any number of runs and commands one after the other. It visits 55,785 states and finds no broken promise. For each of the three changed models it finds the promise of its row broken.

What it leaves out: the form of the address, the 60 seconds, several works, how the start ended, and a server that gives the work once more.

## No proof in this unit

The rules that the unit adds are on a text and on a list. The profile of cargo-anneal in which the first proof is written takes neither, and no Option and no enum with a payload. The proven function is not changed. The scenarios and the model hold the new rules.

## How it is checked

- Each scenario gets a test in cargo, with a server and an agent of the tests, on `ubuntu-24.04` and `macos-26`.
- The scenarios on 60 seconds take a minute each. They run at the same time as the others.
- The scenario on a certificate of another host is shown on Linux alone, because macOS takes authorities from the keychain of the person alone.
- The job `model` of `checks.yml` makes the runs and the searches of both models.
- By hand, before the unit is filed: a real session of Claude Code with a work that asks for a pull request in a repository of a trial. It shows whether a session runs the three commands from the text of the start, in the right order and without a question, and whether it stops before the merge.

## The questions of the design levels

This unit touches the levels code and architecture. The lines that the commands print are its only content.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | A command decides whether a step is taken and keeps it. One function sends what waits, for the commands and for the run | "A step that was told is not told again", "Steps of two works wait" |
| Code | Are different reasons to change kept apart? | The form of an address, the order of the steps and the sending are each in one module | "The address of a pull request has one form", "The steps of a work come in one order" |
| Code | Are external values kept apart? | An address and an identifier are read once into a type of their own, before anything is kept | "An address with a password", "A work that is not here" |
| Code | Does success also hold on the combined path? | A run starts an agent whose session gives the commands of the text to a shell | "The commands of the steps are run" |
| Architecture | Who owns the data and the rules? | The session owns what happened, the record owns what was told and in which order, and the server owns whose work it is | "The step was given up", "A step after the end" |
| Architecture | Do the dependencies point in the intended direction? | The session knows the commands alone. `hivemind` knows no code host and asks none | "Addresses that are sent" |
| Architecture | What is compatible? | A record of the version before is read. A server takes a step that it does not know | "A record of the version before". The second binds a server and stands in the Purpose of `requests-to-the-server` |
| Architecture | How far does a failure reach? | A step that cannot be sent stays on the disk. It holds back the later steps of its work, and in a run also new work and what waits of other works. It holds back no command of another work | "A step that cannot be sent is kept", "A step before it still waits", "A step of another work waits" |
| Architecture | Does a later step put right in silence what the product itself sent unfinished? | No. A step is sent again only when no answer or a fault came, and the server counts it once | "The server fails at a step of the session" |

## Risks

- A session can end without telling it. The work then stays on the web as started, and nothing on the computer notices.
- A session can tell what is not so: a work as completed that is not, or the pull request of somebody else.
- A session can tell a step for the work of another session. It would need the identifier of that work, which stands in a file name of `~/.hivemind/works/`.
- A text on the web can ask the session to tell a wrong step. The steps give nobody a right.
- Nothing limits how many pull requests a session tells.
- While the server is away, a new pull request that waits also keeps the computer from new work.

## Not verified

The trial by hand of "How it is checked" was made once, on macOS with Claude Code 2.1.358, the debug build of c909491, the agent `claude --bg` without a model of its own and a server of the trial on the loopback. The work asked for a file of one line and a pull request in a private repository of a trial, and said not to merge it.

- The session, in the permission mode `auto`, read the work with `hivemind work show`, opened the pull request, and ran `hivemind work link` with its address and then `hivemind work complete`, each from the text of the start and without a question. The server got `pull-request-opened` with that address 122 seconds after `session-started`, and `work-completed` 20 seconds later. The session did not merge the pull request.
- In a try before that one the session called a tool that asked for a permission, and waited for an answer that nobody gave. The server heard nothing after `session-started`. The session was stopped by hand after 9 minutes. The work of the try that went through also said that nobody can answer a prompt.
- A folder that lies in a folder which Claude Code trusts, and is a repository of its own, was not trusted: `claude --bg` ended with 1 there, and the server got `start-failed`.

| What is not known | What shows it |
| --- | --- |
| Whether a session tells `hivemind work fail` when it cannot do the work. No try asked for a work that cannot be done | A work that asks for a thing that cannot be done |
| How often a session without a person stops at a question for a permission, and with which settings of the agent it does not | Works of several kinds, handed over to sessions with those settings |
| Whether the sandbox that Claude Code can put around commands lets them write into `~/.hivemind` and reach the server | A session with the sandbox on |
| Whether the addresses of each code host end with the number. The rule was written from what is known of them, and no page of them was read | The address that the tool of each host prints |

## Scenario review

One run searched the 26 requirements and 70 scenarios of the four deltas. It returned 119 clauses, 17 of them not shown or shown in part, and 10 behaviors.

The build added to "A step is on the disk before it is sent" what becomes of an answer that cannot be written down. A second run searched that requirement alone. It returned 10 clauses, 2 of them not shown or shown in part, and 2 behaviors. The deltas hold 27 requirements and 82 scenarios now.

Ended: 2026-12-28T17:17:32Z

Ended: 2026-12-28T17:38:21Z

Cut:

- `steps-of-a-session`, "A command is refused for a work without a session": split into "A command tells an identifier that it does not know" and "A command is refused for a work whose start failed", because the two say different things and only the second has a reason that lets a command through.
- `steps-of-a-session`, "Two sessions at once": reworded. Its second case joined the end of a work with a pull request after it, which "A pull request after the end" shows.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A text of the session in a request | | "A session tells its steps" |
| A work that is given once more after 404 | | "The server gives the work once more after 409" |
| A path of one part, and an empty part | No part of the path is empty | "Addresses that are sent", "Addresses of something else" |
| A command at a terminal | | "A work that was not done" |
| A further word is passed over and the end is told | A command that gets another number of words tells nothing and ends with 2 | "A word too many and a word too few" |
| The headers and the path of the request of a command, a slow answer, an answer without its body, a certificate of another host | | "The request of a command", "A proxy, a redirect and a server that is silent", "An answer without its body", "A certificate that the system does not trust" |
| Two addresses that differ in one letter, and a step that was given up after 404 | | "Two addresses that differ in one letter", "The step was given up" |
| A command for a step that was told leaves another step waiting | It sends the steps of the work that wait | "Another step of the work waits" |
| A pull request after `work-failed`, and after an end that waits | | "A pull request after the end" |
| A refused address that is repeated in part | | "An address with a password" |
| `complete` and `fail` after `outcome-unknown` | | "The run was killed while the agent started" |
| A broken record of another work stops a command | A command reads the record of no other work | "The record of another work is broken" |
| Two persons at once | | "Two persons at once" |
| The line of a command that waited for 60 seconds | | "A run that stays at work" |
| A run and a command wait for each other | One that waits itself is not at work | "A run and a command wait for one command" |
| Half a record in the place of the whole one after a command was killed | A command that is killed while it writes leaves the record as it was before | "The command was killed while it wrote its step" |
| A command that could not keep its step says that it is kept, or does not say that it is not | It says that the step was not kept, as "The session tells a step with a command, and the command sends it" decided | "The record cannot be written" |

Asked:

- Whether a run goes on with other works after a step that still waits: decided in "A run ends at the first step that still waits". "Steps of two works wait and the server is still away" shows it.
- What becomes of a step that waits while the taking is off: decided in "A command works while the taking is off". "A step waits while the taking is off" shows it.
- Whether a command that is refused after the end sends the steps that wait: it changes nothing, and the requirement "A work ends once" says so now. "A second end of another kind" shows it.
- What becomes of the step of a command that waited for 60 seconds: decided in "A run and the commands take turns". The proposal names it as a cost, and "A run that stays at work" shows it.
- Whether the path of an address may hold words: decided in "The address of a pull request is `https://<host>/<path>/<number>`". The proposal said that an address holds no sentence, and says now what the form keeps out. The requirement says that the words of the path are not looked at.

Dropped:

- A step that is sent again when the work is given once more, and one that is sent before the next step: "The server gives a work twice" of `taking-work` and "A step before it waits" show them.
- Further steps after `session-started`: "A session tells its steps" shows them.
- The key in the outputs of `hivemind work take`: the scenarios of "A run says how it ended" in the main spec `taking-work` show it.
- A step that is on the disk and not only in memory when the computer loses its power, which both runs returned: no test of this repository can take the power away. It is read at the verification of the unit: the record is written by the function that calls `sync_all` on the file and on its folder.
- A session that runs two commands at the same time and finds the work ended: the sentence "of several that wait any can go first" allows it.

Not searched: the scenarios and the sentences that this review added.

## Domains read

Of the notes of the team that are kept outside this repository: `command-line-interfaces`, `url-design`, `distributed-architecture` (one thing over several places, failure and overload), `quint`, and the overviews of `https-clients-in-rust` and `cargo-anneal`. `claude-code`, `code-hosting` and `webhooks` were searched by keyword. `code-hosting` holds nothing on the form of the address of a pull request.
