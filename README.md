# hivemind

A program on a person's computer that takes the work handed over on a web and starts an agent session for it. The computer asks a server outward and takes no connection from outside. A person registers the computer once, and the server is one whose address the person sets.

What is built is these commands. No server comes with them.

| Command | Who runs it | What it does |
| --- | --- | --- |
| `hivemind key set` | The person | Keeps the key by which the computer speaks to its server |
| `hivemind hook add` | The person | Has the sessions of Claude Code that begin from then on take work while they are open, and be told the works that they hold. The server learns of each whether it works or waits. Lets go of the works of a session that its person leaves at the prompt |
| `hivemind hook show` | The person | Prints whether the computer asks for work, what it met last, what became of the last sign of an open session, and whether the sessions of works tell their questions |
| `hivemind hook remove` | The person | Ends that, for the open sessions too |
| `hivemind work take` | The person | Takes one work from the server and starts a session for it |
| `hivemind check take` | The person or `hivemind` itself | Takes one check that a member of an organization sent, and [runs it in a closed place](#the-checks-of-your-organization) |
| `hivemind check run --organization <text> -- <command>` | The person or a script | Has another computer of the organization [run the command on the code of this checkout](#sending-a-check), and ends as it did |
| `hivemind branch show <owner>/<repository> <branch>` | The person or a script | Prints the newest commit that the server knows of the branch, and ends with 1 and an empty output when it knows none or does not answer |
| `hivemind session list` | The person | Prints the sessions that live |
| `hivemind update` | The person | Installs the newest release, or the version that is named after it, as [Installing another version](#installing-another-version) says |
| `hivemind hook run` | Claude Code | Starts the companion of a session that a person opened, and tells a session at each start which works it holds. Tells the server when a person leaves a session at its prompt |
| `hivemind question ask <identifier>` | Claude Code | Tells the server that the session of a work waits at a question for a permission, and hands an answer of the web to the session |
| `hivemind question settle <identifier>` | Claude Code | Keeps that a call ran, so that its question ends after a yes at the terminal |
| `hivemind session accompany <number>` | `hivemind` itself | Is that companion: takes work while the process with this number lives, and tells the server how its session is |
| `hivemind session watch <identifier>` | `hivemind` itself | Watches the session of a work until it ends |
| `hivemind work show <identifier>` | The session | Prints what the work asks |
| `hivemind work link <identifier> <address>` | The session | Tells the server that the session opened the pull request at this address |
| `hivemind work complete <identifier>` | The session | Tells the server that the session did what the work asks |
| `hivemind work fail <identifier>` | The session | Tells the server that the session did not do what the work asks |
| `hivemind work start <name> --what <text>` | A session | Begins a work that the session holds, for others to see, with `--request <text>` and one or more `--part <text>` beside it or without |
| `hivemind work add <name> --what <text>` | A session | Writes a work down that another session is to do, with the same two options or without, and with `--for <person>` one [for another person](#a-work-for-another-person) |
| `hivemind work claim <name>` | A session | Has the session hold a work that nobody holds, and with `--said <text>` also one that another session holds, for the words in which a person asked for that |
| `hivemind work request <name>` | A session | Writes what a person asked for with a work that the session holds: `--request <text>`, the whole list of `--part <text>`, or both |
| `hivemind work append <name>` | A session | Writes one or more `--part <text>` behind those of a work that nobody holds or that the session holds, and leaves its holder and each other value as they were |
| `hivemind work tick <name> <number>` | A session | Marks the part with this number as done |
| `hivemind work untick <name> <number>` | A session | Marks the part with this number as not done |
| `hivemind work note <name>` | A session | Writes how a work stands that the session holds: `--progress`, `--waits`, `--next`, and `--branch <repository>:<branch>` with or without `--pr <number>` |
| `hivemind work release <name>` | A session | Gives a work back that the session holds, with `--next` or without |
| `hivemind work complete <name>` | A session | Ends a work that the session holds as done |
| `hivemind work list` | A session or the person | Prints the works that are not done, and who holds them. Those that wait for the person of the computer and those that the session opened [for a person](#a-work-for-another-person) stand in groups of their own, the second also when they are done |

The first text of a session that was started for a work names `show`, `link`, `complete` and `fail` to it. The commands that take a name are those of [the record of works](#the-record-of-works).

What `link`, `complete` and `fail` tell of an identifier is a step of the work. A step that the server did not take waits on the computer. The watcher of the session tells it within about a minute. Without a watcher the next of these three commands for the same work tells it, or the next `hivemind work take` or round of a companion while the taking is on.

It is written in Rust. The taking of a work, the telling of its steps, the watching of its session, the companions of open sessions and the questions of a session each have a model in Quint. Nine functions are proven with `cargo-anneal`: they decide whether time is left for a start, whether a process is that of the session, what a watcher does next while that process is there and when it is not, whether a round is due, how long the pause is after failures and with what the server said, whether there is room for another session, and whether an answer of the web allows a call, denies it or decides nothing.

The specs are in `specs/`, one folder a part, and a change to them is a unit in `units/`, kept with `spec-units`.

## Installing

A [release](https://github.com/Pleand-inc/hivemind/releases) holds an archive for macOS, on Apple silicon and Intel alike, and one for each of the two kinds of Linux, on x86-64 and on arm64. The program for macOS needs macOS 11.0 or a newer one, and the program for Linux needs the C library of Ubuntu 24.04 or a newer one. There is no program for Windows.

These lines install the newest release on macOS and on Linux. They save the install script and start it when it arrived whole, and it puts the program at `~/.local/bin/hivemind`:

```sh
(
  cd "$(mktemp -d)" &&
    curl -fsSLO https://github.com/Pleand-inc/hivemind/releases/latest/download/install.sh &&
    sh install.sh
)
```

The script needs no rights of an administrator. It compares the archive with its checksum and starts the program once before it puts it in use. When `~/.local/bin` is not in your `PATH`, it gives the line that puts it there.

For one version write `releases/download/v0.5.0` in the place of `releases/latest/download`, with the number of that version.

### Installing another version

`hivemind update` installs the newest release, and `hivemind update <version>` that version, such as `hivemind update 0.5.0`, also an older one. A version up to `0.4.0` has no `hivemind update`: where one is installed, the lines above bring a newer version.

- The version that was in use before stays on the computer. `hivemind update` with its number puts it in use again without a download. Every other version is deleted.
- Nothing looks for a new version by itself.
- A companion and a watcher that run go on with the version that they began with.
- A hook that names `~/.local/bin/hivemind` stays as it is and starts the version in use.
- On a Mac `hivemind update` cannot install a release up to `0.4.0`, because these hold no archive for macOS.

### Leaving the package of an earlier release on a Mac

The releases up to `0.4.0` had a package for macOS. Its program stays at `/usr/local/bin/hivemind` after an installation. When the hook of Claude Code names that program, this line makes it name the new one:

```sh
~/.local/bin/hivemind hook add
```

Delete the program of the package when no session of Claude Code is open that began before, because such a session goes on calling it:

```sh
sudo rm -r /usr/local/bin/hivemind /usr/local/share/doc/hivemind
```

### A copy that a browser downloaded on a Mac

The program for macOS carries no signature of Apple and is not notarized, so macOS can block a copy that a browser downloaded. The lines of this section download with `curl` and do not meet this.

### Building it where no file of a release fits

With Rust and a compiler of C, `cargo build --release --locked` in a clone of this repository writes `target/release/hivemind`. Put it into a folder of your `PATH` where it can stay.

### The licences of the libraries

`THIRD-PARTY-NOTICES.txt` holds the licences of the libraries in the program. An installation puts it beside the program into the folder of the version, `~/.local/share/hivemind/versions/<version>`, and each release holds the file under that name.

### When a hook names another build

A hook that a build in another folder added goes on naming that build after an installation. This line makes it name the installed program:

```sh
~/.local/bin/hivemind hook add
```

### Taking the program away

Take the hook out first, and delete the program only when that succeeded. Otherwise Claude Code shows a hook that failed at the start and at the end of each session. These lines do both, and delete every version:

```sh
~/.local/bin/hivemind hook remove &&
  rm -r ~/.local/bin/hivemind ~/.local/share/hivemind
```

The folder `~/.hivemind` stays, with the settings, the key and the records in it.

## Setting a computer up

Install the program as the section "Installing" says. Then write `~/.hivemind/settings.json`:

```json
{
  "server": "https://work.example/hivemind",
  "folder": "/srv/projects",
  "take": true
}
```

`folder` is where sessions are started, and `take` turns the taking on. Claude Code starts a session only in a folder whose trust prompt the person accepted once, and a repository of its own below such a folder has a prompt of its own. Nobody sits in front of a session that was started this way: when it asks for a permission, it waits until somebody answers, as [When a session asks for a permission](#when-a-session-asks-for-a-permission) says.

A session is started with `claude --bg`, and its process is found with `claude agents --json`. An agent other than Claude Code needs three more settings, each a list of texts with a program and its arguments. `agent` starts a session, prints the id of that session and ends. `sessions` prints the sessions as an array in JSON, each with its `id` and with the number of its process as `pid`. `stop` gets the id of a session as its last argument and ends that session. When the process is not found within 30 seconds after the start, the server hears that the start failed and that a session may run.

Keep the key that the server gave the computer, take one work to see that all of it fits together, and have the open sessions take the next ones:

```sh
<a command that prints the key> | hivemind key set
hivemind work take
hivemind hook add
```

Whoever can hand over work on the web, and whoever controls the server, can then have an agent work on the computer, with the rights that the settings of the agent give. With `"answers": true` in the settings they can also allow what the agent has to ask for, one call at a time.

A person who writes a server reads the spec `requests-to-the-server`.

## While Claude Code is open

`hivemind hook add` puts one hook into `~/.claude/settings.json`, or into `settings.json` of the folder that `CLAUDE_CONFIG_DIR` names, for the start of a session and for its end. Every other setting stays, and the file is written with an indent of two spaces. The hook names the program at the path by which you called it, so give the command again after you moved the program. Give it once more too when an earlier version put the hook in at the start alone, which the line `leaving` below says.

Claude Code runs the hook when a session begins and when it ends. At the start of a session that you opened at a terminal, or that you reach from another device, the hook starts a companion: a process of `hivemind` that takes work and tells the server [how the session is](#what-the-server-learns-of-an-open-session). It ends within about 10 seconds after the session, and within about half a minute when the server or Claude Code gives no answer. A run of `claude -p`, a session in the background and a cloud session get none. A session that was open before gets one when Claude Code begins it anew, such as after `/clear`.

- The companions of all open sessions take turns. One of them does what `hivemind work take` does, and 30 seconds later the next round begins. After rounds that failed the pause grows to 5 minutes. The server can name another pause.
- While one session of a work is at work, no further work is asked for. The key `concurrent` in the settings, a whole number from 1 to 100, allows more at a time: `"concurrent": 2`.
- While the computer is busy, no work is asked for, and the server keeps it for another computer or for later. It is busy when its load of the last minute is 2 or more for each processor. The key `load` in the settings, a whole number from 1 to 1000, sets another limit: `"load": 5`. `hivemind work take` takes a work on a busy computer too.
- A work starts also while you are in the middle of something else. Its session stands in `claude agents` and in `hivemind session list`.
- The server can give a work a time. When it is over, the session of the work is ended with `claude stop`, in the middle of what it does and also when you went on with it yourself. What it did not commit stays in its folder.

`hivemind hook show` prints six lines, with a tab between their parts:

| Line | What it says |
| --- | --- |
| `hook` | The program that the hook at the start of a session names, or `none` |
| `leaving` | The program that the hook at the end of a session names, or `none`. When only the one at the start is there, the line says that `hivemind hook add` puts this one in |
| `companions` | How many open sessions have a companion |
| `round` | When the last round ended, in UTC, and what it met, such as a session that it started or a key that is missing. `none` before the first one |
| `signs` | When a companion last told the server how its session is, or could not, in UTC, and what it met, such as the status that the server answered. `none` before the first time, and `off` with `"signs": false` |
| `questions` | What becomes of [a question for a permission](#when-a-session-asks-for-a-permission): `answered on the web`, `told` when only the terminal answers it, or `not told` or `unknown` with the reason |

To stop:

- `"take": false` in the settings: the next round asks for nothing, and `true` turns it on again.
- `hivemind hook remove`: the hook is taken out, and the companions end within about 10 seconds. The section "Taking the program away" gives it with the line that deletes the program.
- Close the sessions.

A session that was started for a work goes on in each of these cases.

### What the server learns of an open session

The companion looks every 10 seconds at how its session is, with `claude agents --json`, and tells the server, so that a web can show it:

| What it tells | When |
| --- | --- |
| `working` | A turn goes on, or something runs in the background that Claude started |
| `asking` | Something on the screen waits for you, such as a question for a permission or an open menu |
| `idle` | The session waits for your next prompt |
| `unknown` | The session lives, and `hivemind` does not know what it does |
| `gone` | The process of the session ended, also when it was killed or the terminal was closed. After `/clear` it is told of the session before |

- A change is told within about 15 seconds, and without one the server hears every 5 minutes that the session lives. When a computer sleeps or has no network, the server hears nothing, and `hivemind` does not call that an end.
- What leaves the computer is the id of the session and one of these words, for each session that you open, also for one that holds no work. Nothing that you or Claude wrote goes with it, no folder, no name of the computer and nothing on what is asked.
- The session of a work is left out, because [its watcher](#while-the-session-of-a-work-lives) tells that it lives.
- A server that knows no such request changes nothing for the session. The companion asks it again once a minute, and the line `signs` says what it answered.
- What is kept on the computer is in two files of `~/.hivemind`. `listed.json` has the id, the number of the process and the state of each session that Claude Code lists, so that the companions of several sessions read the list together. `sign.json` has what became of the last sign.
- `"signs": false` in the settings turns this off from the next look on, and the companions go on taking work. `take` and `remind` do not turn it off.

### What a session is told at its start

The hook also asks the server which works of [the record](#the-record-of-works) the session holds, and Claude Code puts the answer into the conversation. This happens at each start: when a session begins, when it is resumed or branched off, and after `/clear` and a compaction.

- The session gets the works that it holds, as `hivemind work list` prints them, and the number of the others. Texts that are too long together are shortened, and the text says so.
- It also gets the works that were [let go of when you left it](#what-happens-to-the-works-when-you-leave-a-session), each with the command that claims it again. The hook claims none by itself.
- It gets the works [for a person](#a-work-for-another-person) in two groups: those that are for the person of this computer and that no session holds, each with its texts, with the session that opened it and with the command that claims it, and those that the session opened for a person, each with its texts and with who holds it, that nobody does or that it is done. A work that was let go of stands with its command alone.
- The works that the session holds and those that were let go of get their room first. The two groups get what is left of it, and their texts are shortened, or works left out, when that is too little. The text then says so.
- Told are the sessions that you opened, and the session of a work also when it runs in the background. The second is told too how to read what its work asks and how to tell the server of its end.
- When the works could not be read, the session is told that and why. The start waits up to 5 seconds for the server.
- When you have to mend something before the works can be read, such as the settings, the key or the address of the server, a line on the screen says what is wrong and what to do. It comes at each start until that is done, and not after a compaction. A server that gives no answer or is not well brings no line.
- Claude Code keeps this line in the conversation. A session that you resume shows the lines of its earlier starts again, and the time in each, in UTC, says when it was true.
- The server gets the id of each session that you open, at each start, or the identifier of its work. The hook writes nothing into the record but [what `/clear` changes](#what-happens-to-the-works-after-clear).
- `"remind": false` in the settings turns this off, with the line on the screen, and the companions go on.

### What happens to the works after `/clear`

`/clear` ends the session and begins another one in the same window. The works that the first one held pass on to the second, which is told at its start whose works it holds. Nothing passes on at `/branch`, and nothing passes back when you resume the first session: take a work over there [with your words](#taking-a-work-over-from-another-session).

- This holds for the sessions that you open. The session of a work keeps its work, because its watcher tells of its end.
- The hook at the end of the first session writes a note into `~/.hivemind/cleared`: the id of the session and its process. The hook at the start of the second one reads it. An earlier `hivemind hook add` that put the hook in at the start alone leaves no note, and the second session is then told to have it put in anew.
- The server gets the id of the second session and those of the sessions before it in that window, 50 at most.
- When the server did not pass the works on, the second session is told so once, with the reason and with the command that takes a work over when you ask for it by its name. The works stay with the first one.
- When it is not known whether they were passed on, or when the server does not know the request and answers with 404, the note stays, and the next `/clear` in that window asks for the works again. After an answer with 409, by which the server refuses them for good, the note goes.
- A note that nothing used goes at the first `/clear` on the computer after its window was closed.
- `take` and `remind` do not turn this off. With `"remind": false` the second session is told nothing.

### What happens to the works when you leave a session

When you end a session at its prompt, such as with `/exit`, the hook tells the server that you left, and the server lets go of each work that the session holds. Another session can then claim it, and yours can when you resume it.

- `/background` is such an end too. The session goes on under a new id and holds none of these works until it claims them.
- A session that you reach from another device, such as with Remote Control of Claude Code, has no prompt there. You leave it by archiving it. Its works are let go of 10 to 20 seconds after its process ended, or a little later. They stay held when the program that runs these sessions is stopped, because the sessions can come back then. For this the hook writes a note with the id of the session into `~/.hivemind/ended`, which goes after that time or when the session begins again.
- The works stay held when the terminal is closed or the process is stopped, and the session holds them still when it is resumed. After `/clear` they [pass on to the session that follows](#what-happens-to-the-works-after-clear).
- When works did not pass on after a `/clear` in that window, the hook tells the server that you left the earlier session too, and its works are let go of as well.
- Told are the sessions that you opened. The session of a work is left out, because its watcher tells of its end.
- The server gets the id of each session that you leave, and not why it ended. A server that knows no leavings and answers 404 changes nothing, and the works stay held. When yours answers the address with another status, such as 403, give `hivemind hook add` again only after it knows leavings: until then each end shows the line of a leaving that was not taken.
- The end waits up to 5 seconds for the server. When the server did not take it, Claude Code shows a line that says so, and nothing is sent later.
- `take` and `remind` do not turn this off.

## While the session of a work lives

`hivemind work take` and a companion start a watcher for each session that they start. The watcher is a process of `hivemind` that lives as long as the process of the session, also after the terminal was closed. No process of `hivemind` stays when neither a session of a work nor one that you opened lives, and nothing is installed that the operating system keeps up.

- Once a minute the watcher tells the server that the session lives. That says that its process is there, and not that the session gets on.
- When the process is gone, the watcher tells the server that the session ended, within 40 seconds, unless the session told an end of its work before. Then the watcher ends.
- A watcher that is missing, such as after a start of the computer, is started by the next `hivemind work take` or round of a companion while the taking is on. Until then the server hears nothing of that session.

`hivemind session list` prints a line for each session that lives, with a tab between its four parts:

| Part | What it says |
| --- | --- |
| 1 | The identifier of the work |
| 2 | The number of the process of the session |
| 3 | `working`, or `ended` when the session told an end of its work and its process is still there |
| 4 | `watched`, or `unwatched` when its watcher is missing |

## When a session asks for a permission

The session of a work waits when Claude Code asks for a permission. The question stands at the terminal of the session, which `claude attach` opens with the id that `claude agents` lists, and `hivemind` tells the server of it. The key `answers` in the settings says what the server gets:

| `answers` | What the server gets | Who can answer |
| --- | --- | --- |
| `false`, or no such key | That the session waits, under an identifier made at random | You, at the terminal |
| `true` | Also the name of the tool and its input, such as a command or the text of a file. The input can hold a password | You at the terminal, and somebody on the web. The first answer decides |

- An answer of the web allows or denies the one call that was asked, and no later one.
- A choice between options and the approval of a plan are told without what they ask, and only the terminal answers them. An input of more than 65,536 bytes arrives in part, and the web can deny it but not allow it.
- After a yes at the terminal, the question stays open on the web until the call ended. An answer of the web in that time changes nothing.
- When nobody answers for 24 hours, the question ends on the web and stays at the terminal.
- A change of `answers` holds from the next request to the server on, also for the sessions that live. A question that was told without its text stays without it.

`hivemind` hands the hooks for this to Claude Code when it starts the session, with the option `--settings`, and changes no file of its settings. It does so only when the program in `agent` is called `claude` and `agent` holds no `--settings` of your own, because Claude Code takes one. Otherwise the session starts without them, the server hears of none of its questions, and `hivemind hook show` says `not told`.

What is kept of a question in `~/.hivemind/questions` holds nothing of its text, and the watcher removes it when the session ended.

## The record of works

A session of Claude Code writes down at the server what it works on, so that no second session begins the same and another one can go on with what is left. This holds for a session that you opened and for one that was started for a work. It needs the address of the server and the key, and neither the taking nor the hook.

```sh
hivemind work start move-the-button --what 'Move the button to the left' \
  --request 'Move the button to the left, and look at the phone too' \
  --part 'Move the button' --part 'Look at the phone'
hivemind work note move-the-button --progress 'The button moved' --branch engine:feat/move --pr 12
hivemind work tick move-the-button 1
hivemind work list
hivemind work tick move-the-button 2
hivemind work complete move-the-button
```

With the hook, a session is told at its start [what it holds](#what-a-session-is-told-at-its-start) and the command `hivemind work list`. But for the `claim` of a work that was let go of or that waits for the person, nothing tells it the other commands. Name them where your sessions read their instructions, such as a `CLAUDE.md`.

- A name is made of lower-case letters from `a` to `z`, digits and hyphens. The identifier of a work that was handed over is no name.
- The server decides who holds a work. A command that ends with 0 prints the work as the record then has it, and `release` prints that this session does not hold the work. One that ends with 1 says that it wrote nothing and why, that it wrote one part of what it was given and not the rest, or that nobody knows whether it wrote. In the last two cases the session can give the same command again.
- `hivemind` keeps nothing of these commands on the computer and sends none of them later.
- The request is what the person asked for, in the words of the person, and a part is one thing of it that is done or not done. The list shows both, so that the next session sees what was asked and what of it is left.
- `request` writes the request or the parts in place of those that the work has, such as when the person asks for one thing more. A part that is given again keeps its mark only with the same text. The list can show a long text shortened, and `claim` of a work that the session holds prints the texts whole.
- `append` puts a part into a work that gathers things which nobody is at yet, without a claim of your own: `hivemind work append loose-screws --part 'The left door squeaks'`. It reads the works, claims the work, writes its parts with the new one behind them and gives it back, so other sessions see it as held for that moment. A work that the session held stays with it. A part that the work has already, to the character, is not written again. When the command ends with 1, its line says whether the parts are written and whether the session may still hold the work, which `hivemind work release` gives back.
- Give several parts to `append` in one command. Two of these commands that one session runs at the same moment for one work can lose a part of one of them.
- `complete` ends a work also while parts are not done, and then says how many.
- A note replaces the values that it names and leaves the others, and the request and its parts too. An empty text empties a value, and a branch is added to those that the work has.
- Put the words of a person between single quotes in a shell, and write a single quote in them as `'\''`. Between double quotes the shell runs what stands between backticks or in `$(…)`, and puts its output into the request.
- The commands that write run in a session of Claude Code alone, because the session is the holder. `list` runs at each terminal, and then shows no work as held by this session.
- When the server keeps the works of several organizations apart, a work goes to the default that the server has for the computer. `--organization <organization>` names another place and `--without-organization` the one of no organization. `list` shows every place and names each that the server could not read.

Whoever the server shows a work can read each text that a session wrote into it, the words of the person in the request among them, and an organization can have many members. Put nothing into them that those people are not to read: `hivemind` sends the texts as they are and looks for no password and no path in them. Beside them the server gets the id of the session, or the identifier of its work, and with the key it knows the computer. The spec `requests-to-the-server` has a server give other sessions the first eight characters of that id alone.

### A work for another person

Two persons can share one record. When a session needs something that only the other side can do, it writes the work down for that person:

```sh
hivemind work add push-the-branch --what 'Push the branch of the lift' \
  --request 'Push feat/lift, and say when it is there' \
  --part 'Push feat/lift' --part 'Say when it is there' --for 'Ben Lee'
```

1. The server finds the person and writes the work, and the command prints it with the person as the server names them.
2. With the hook, each session of Ben Lee that starts is told of the work, of the session that opened it and of the command `hivemind work claim push-the-branch`, until a session claims it.
3. The session that claimed it holds it like each other work. It marks the parts with `tick`, answers with `hivemind work note push-the-branch --progress 'Pushed at noon'`, and ends the work with `complete`.
4. The session that opened it reads in `hivemind work list` who holds it, which parts are done and the progress, and is told the same at each of its starts. Once the work is done, it reads that for as long as the server gives it.

- The server decides by which texts it knows a person, such as a name. When it knows no such person in the place where the work goes, or more than one, the command writes nothing and says so, with the texts that name each of them when the server gives these.
- When the answer names no person, the command ends with 1 and says that it is not known whether the work was written. A server that keeps no works for a person refuses the command.
- A session that is open already is told at its next start, such as after a compaction, and finds the work in `hivemind work list` before that. Several sessions of the person can be told of one work, and the first that claims it holds it.
- No command changes the person of a work. To take one back, claim it and complete it.
- Whoever the server shows the work reads for whom it is.
- Whoever may open a work for a person can put a text into each session of that person, at each start until a session claims the work. The line above these works says that another session wrote the text and that no person said it in this session. Nothing makes a session heed that.

### Taking a work over from another session

A work of a session that [its person left at the prompt](#what-happens-to-the-works-when-you-leave-a-session) is held by nobody, and `hivemind work claim` without the words of a person takes it. In every other case a work stays held when its session is gone or went on with something else. Another session takes it over when a person asks for that, by the name of the work, in the conversation of the session that is to have it:

```sh
hivemind work claim move-the-button --said 'take over move-the-button'
```

`--said` holds the words as the person wrote them. A part of a message is enough, and white space can differ. `hivemind` looks for them in the file in which Claude Code keeps the conversation, and sends nothing when no message that a person wrote there holds them. The server then decides.

- Ask in the session itself, in words that hold the name of the work. "Yes" to a question of the session is not enough.
- The words go to the server and stay in its record. The rest of the conversation does not leave the computer.
- The text with which a session was started in the background does not count. Open such a session with `claude attach` and write there.
- The session from which the work was taken is not told before its next start. End it when it still runs.
- After `/clear` the works [pass on without this](#what-happens-to-the-works-after-clear). When the session was told that they did not, take them over in this way.

### What the terminal is told

A terminal can show in the row of a tab which work its session is at. The terminal hanji does so. It gives the agent in each tab the variable `HANJI_HOLDER` with the absolute path of a program, and `hivemind` runs that program with the word `tell` and hands it two texts on its standard input:

```json
{ "asked": "Move the button to the left, and look at the phone too", "place": "move-the-button" }
```

`asked` is the request of the work, or what the work is when it has no request, and `place` is its name. Two empty texts say that there is no work.

| When | What the terminal is told |
| --- | --- |
| After `hivemind work start`, `claim`, `request`, `tick`, `untick` and `note` | The work of the command |
| After `hivemind work release` and `complete` | No work, also when the session holds others |
| After `hivemind work append` | Nothing. The row stays as it is |
| At a start of the session, with the hook, when it holds one work | That work |
| At a start, when it holds none | No work |
| At a start, when it holds several, or its works were not read | Nothing. The row stays as it is |
| When the session ends | Nothing. The row goes on saying what the tab was for |

- Only a session that you opened tells its terminal. The session of a work, a run of `claude -p` and a cloud session tell none.
- `hivemind` hands the request over whole. hanji keeps its first line, up to 80 characters, on the disk with the tab, and shows it in each window on that tab, one on another device included.
- A command and a start wait for the program 1 second at most, and end it then. A telling that failed changes nothing of what they print, and nobody is told of it. To see why a row stays empty, run `echo '{}' | "$HANJI_HOLDER" tell` in a command of the session: hanji then prints why it takes no telling, and changes nothing when it does.
- Without the variable nothing is run. `"remind": false` in the settings ends the telling at a start, and none ends the one after a command.
- Any terminal can take part by giving the variable to the programs in it, with the path of a program that takes these two texts.

## The checks of your organization

A computer can run checks, such as the tests of a repository, that another member of an organization sent to the server. It does so only for the repositories that you name in `~/.hivemind/settings.json`:

```json
{
  "checks": [
    {
      "organization": "01890a5d-ac96-774b-bcce-b302099a8057",
      "repository": "engine",
      "folder": "/srv/projects/engine",
      "reads": ["/home/ada/.cargo/registry"]
    }
  ]
}
```

`folder` is your checkout of the repository. A check gets its commits from there and from what the sender added, and your files, your branch and your index stay as they are. When a commit is missing, `git fetch` runs in the checkout.

While a session of Claude Code is open, its companion asks for a check every 30 seconds, unless the computer is busy or a check is at work. `hivemind check take` asks once. `take` has nothing to do with it, and one check runs at a time.

A check runs in a closed place:

- It writes only into a folder of its own, which is deleted after it.
- It reads that folder, the system and the installed programs, and none of your other files. `reads` opens further folders for reading, such as the folder in which a package manager keeps what it loaded. Open none that holds a key. With the store of `pnpm`, the command of the check needs `pnpm install --offline --frozen-lockfile --frozen-store`.
- It has no network. On macOS that holds for `127.0.0.1` too, so a test that starts a server of its own fails there.
- It does not reach your keychain, your clipboard, your screen or your other programs.

It can use the processors, the memory and the disk for as long as the server says, an hour at most. What it writes to its output goes to the server. On macOS a program of a check that hides from `hivemind` can go on after the check, and it stays in the closed place.

On Linux the closed place is made by `bwrap`, from the package `bubblewrap`. Where it is missing, or where the system does not let it make a place, no check runs and the server is told so. Ubuntu 24.04 lets it only after an administrator allowed it.

To stop, take the entry out of `checks`. A check that runs goes on to its end.

### Sending a check

In a checkout whose remote `origin` is the repository:

```sh
hivemind check run --organization Acme -- make test
```

Another computer of the organization runs the command on the code of your checkout, at its root and without a shell. Your computer waits, prints the output when the command ended, and ends with its exit status. `--ends-after <seconds>` sets a shorter time than the hour after which the other computer ends the command. Ctrl-C ends the check there too.

The code is what your checkout holds at that moment, without a commit made for it:

- Every file that git does not ignore leaves your computer: what you changed, and new files too. Look for a new file that holds a secret and that no ignore file names. The code goes to the server, stands in the database of the organization until the check is over, and goes to the computer that runs it.
- Only the commits that the remote lacks are sent, 3,000,000 bytes at most. The submodules that are checked out and the repositories within the checkout go along.
- A file that git keeps with Git LFS arrives as its pointer.

The output is what the command wrote to its standard output and to its standard error, as one text, and of a longer one the last 1,000,000 bytes. Your computer takes it as the other one tells it.

| Status | What happened |
| --- | --- |
| That of the command | The command ended |
| 124 | Its time was over, or it wrote more than the other computer keeps |
| 75 | No other computer ran it to its end: none takes checks of this repository, none came within 2 minutes, or one could not run it. The line on the standard error says which |
| 129, 130 or 143 | A signal ended the wait, such as Ctrl-C |
| 2 | The words of `hivemind check run` do not fit |

With 75, a script runs the command on this computer:

```sh
hivemind check run --organization Acme -- make test || { [ $? -eq 75 ] && make test; }
```

## Checks

```sh
git submodule update --init
pnpm install
pnpm run test
pnpm run lint:rust
pnpm run format:check
pnpm run specs:check
pnpm run comments:check
for model in models/taking.qnt models/telling.qnt models/watching.qnt models/accompanying.qnt models/questioning.qnt models/passing.qnt models/following.qnt; do
  code-checks/node_modules/.bin/quint test "$model" --main asBuilt --backend typescript
  code-checks/node_modules/.bin/quint verify "$model" --main asBuilt --backend tlc --invariant safe
done
```

`quint verify` needs Java 21. The proof is checked on Linux with x86-64 alone, after `cargo anneal setup`:

```sh
cargo anneal verify --request crates/hivemind-rules/proof/request.json
```

A pull request runs all of it in the workflows `checks.yml` and `proofs.yml`, the proof when its crate or its workflow changed. The tests run there in parts at the same time, `TESTS_1` to `TESTS_3` of `checks.yml`, and a test that is in none of them fails the check. A pull request that changes a file of `release/`, a workflow that makes the files of a release, `Cargo.toml` or `Cargo.lock` also runs `installers.yml`, which makes these files, installs them on machines of GitHub and releases nothing.

## Releases

A push to `main` releases the version that `Cargo.toml` states, with the workflow `release.yml`. A pull request into `main` passes when that version is new, so raise it in `Cargo.toml` and in `Cargo.lock` before. A version that a release has is never given again.

## Licence

Apache-2.0, in `LICENSE`.
