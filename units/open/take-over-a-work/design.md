# Design

## Context

A session writes the record of works with nine commands. `hivemind work claim` takes a work that nobody holds and is refused with `held` when another session holds it. The designs of that are `units/filed/2026-12-29-hold-a-work-from-a-session/design.md` and `units/filed/2026-12-30-keep-the-request-of-a-work/design.md`, called "the first filed design" and "the second filed design" below. Both left the taking over of a work to this unit, and the second one lists what it needs.

After this unit a work changes its holder in this way:

1. A person asks a session to go on with `move-the-button`. The session runs `hivemind work claim move-the-button` and is refused: another session holds it. The line says who, and that a person can have it taken over.
2. The session tells the person. The person writes "take over move-the-button, the other one is gone".
3. The session runs `hivemind work claim move-the-button --said 'take over move-the-button'`.
4. `hivemind` finds these words in a message that the person wrote in the conversation of this session, and sends them.
5. The server sees that another session holds the work and that the words name it. It makes this session the holder, and keeps the words and the earlier holder. The command prints the work.
6. When the earlier session lives after all, its next command on the work is refused with `not-holder`.

What holds from before and is not opened here: the computer asks outward only; the server and its database decide, and the program asks, tells and prints; no program of `hivemind` stays up when no session lives; a session believes only the answer to its own command; the commands keep nothing on the computer.

There is a server whose record has a function that takes a work over already, written for an earlier set of commands. It takes the name, the session and the words. Those commands look for the words in the conversation too, with a reader of their own. "The function of the record" and "the earlier commands" are these.

The levels are the architecture level, for who owns the rule and what older programs and servers meet, and the content level, for the lines that a session reads.

## Decisions

### The words of a person lift the refusal of a claim, and are needed for nothing else

`--said` is an option of `claim`. The request is the one of `claim` with the field `said`. When no other session holds the work, the server answers as if the words were not there.

Reason: the first filed design puts the taking over into `claim`, because a claim asks for a work that is there, and the words lift what refuses it. Between the list that a session read and its command the holder can have released the work. The session then gets it all the same, which is what the person asked for. The function of the record refuses an open work with a word of its own. With one command for both, no session has to try the other one.

Rejected:

- A path of its own, such as `/works/<name>/take`. It says to an older server that something is asked that it does not know, by a 404. The answer `held` of such a server says as much: the session does not hold the work.
- That a claim with words is refused when nobody holds the work. The session would have to give the same command without the words.

Cost: the answer does not say whether the work was taken from somebody or was free. Whoever wants to know has the refusal of the claim before, or the list. A server can add a field for it later, which older programs pass over.

### The computer looks for the words, and the server for the name in them

| Who | What it decides |
| --- | --- |
| `hivemind` | Whether a person wrote these words in the conversation of this session |
| The server | Whether another session holds the work, whether the words hold its name, and whether it is taken over |

Reason: the conversation is on the computer, and nothing of it but the words is to leave it. Every other rule is one of the record. A copy of it on the computer could differ, which is why the second filed design leaves the rules of the request to the server too.

So the command looks into the conversation also when the session holds the work already or nobody does: it cannot know that before the server answers. White space alone stands in no message by the rule of the comparison and is not sent. The server has `no-words` all the same, for a program of somebody else.

Rejected:

- That the computer sends the words without looking. A session that sums up what it remembers, or that thinks a person would agree, would take the work of another one. This check is what the unit is there for.
- That the computer sends the message, or the conversation, and the server looks. A message can hold a password beside the words.
- That `hivemind` finds the message by the name of the work, and the session gives no words. A person names a work also in a question or when it is not to be touched. The session has to say which words it takes for the asking, and the record keeps them.

Cost: a server has only the word of the computer for it. Whoever has the key of the computer can send any words. The same holds for the session that a request names.

### The words are those of a message, with any white space

Each run of white space is one space for the comparison. Everything else has to be the same, and the words have to stand in one text of one message. They do not begin or end inside a run of ASCII letters, digits and hyphens. The server gets the words as the session gave them, and does not count a name that stands in them only inside a longer one.

Reason: a session copies a sentence out of a message of several lines into one line of a shell. That changes white space, and nothing else. The earlier commands compare in this way.

The runs are those of which a name of a work is made. Without them "take over move-the-button-again" would give the words for the work `move-the-button`, which the person did not name. Letters of other scripts end a run, because some languages write a particle right behind a name. The function of the record looks for the name anywhere in the words, so the server has to change there.

Rejected:

- Without regard to capital letters, to a full stop or to the form of a word. Each such freedom lets a sentence through that the person did not write, and a session can copy the words exactly.
- The whole message alone. People ask for several things in one message.
- Words across two messages or two parts of one. "Do not" in the one and "take over" in the other would give a sentence that nobody wrote.

Cost: words can be cut out of a sentence that says the opposite, such as `take over move-the-button` out of "do not take over move-the-button". The record keeps the words that were given and not the message.

### What a person wrote is what Claude Code marks as written by a person

Claude Code marks a message with `origin.kind`. The trials and the counts below are of version 2.1.358 and of the versions before it on one Mac:

| Line | Mark | Counts |
| --- | --- | --- |
| A message typed at the terminal, also one that begins with the name of a skill | `user`, `human` | Yes |
| A message sent while the session works | At the end of a command `attachment` with `queued_command`, `human`, or a line as above | Yes |
| A message of another session, or a notice of a task that ended | `peer`, `task-notification` | No |
| The result of a tool, among them the answer to a question that the session asked with a tool | None | No |
| A text that Claude Code puts in, a summary, a built-in command such as `/clear` | None | No |
| The text of `claude -p` | None | No |
| The text of `claude --bg` | `user`, `human` | No, by the next decision |

Reason: it is a mark that is there for this, and the reader names what counts and not what does not. A new kind of line of a later version counts for nothing until somebody looked at it. The reader of the earlier commands goes by the same two forms.

Rejected:

- A hook that gets each message of a person, `UserPromptSubmit`, whose form Claude Code documents. `hivemind` would have to keep what a person writes, in each session, for a command that is given now and then. It would need the hook in the settings, which the commands on the record do not need today, and a session that was open before would have nothing.
- `/export` and `claude -p --resume`, which the documentation names for scripts. The first needs a person at the terminal, and the second asks a model, which can answer anything.
- To take each line with the type `user` for one of a person. Results of tools and messages of other sessions have that type.

Cost:

- The documentation of Claude Code says that the form of these lines is internal and changes between versions. A version that renames the mark stops the taking over, with the line that no message holds the words. The scenarios hold the forms, so a new one is a change of the spec and of one module.
- A version before the mark, and a program around Claude Code that sets none, have no message that counts.
- An answer that a person picks or types when the session asks with a tool does not count. The person writes a message then.
- What a person pastes counts as written by the person, also when another session wrote it.
- The whole of such a text counts. In 9,148 messages with the mark from 30 days, nothing that Claude Code put in stood in the text of a person but the marks around the name and the words of a skill, in 2 of them.

### The text that started a session in the background does not count

It is the first message of a person in a file, when its line has `"sessionKind":"bg"`. In 45 of 47 files of such sessions it is the first line with the type `user`. The other two begin with the summary of a conversation that was shortened.

Reason: `hivemind` starts its sessions with `claude --bg` and a text of its own, and Claude Code marks that text like one that a person typed. In a trial the two lines had the same marks. The same holds for a session that another program or another session started in this way: whoever gives the text can write "take over" for a person who never said it.

A person who opens such a session with `claude attach` and writes in it has the mark too, and that message is not the first one. So it counts.

Rejected:

- To leave out the exact text of the start of `hivemind` alone. A session that starts another one with `claude --bg "take over move-the-button"` would then give itself the words.
- To let nothing count in a session in the background. A person who opens a session that waits, and asks it for this, is a person who wrote in this session.
- To leave out the first line with the type `user` alone. When Claude Code puts a line in before the start, the text of the start would count.
- That the text which was handed over on the web counts for its session. It is no message of the conversation: the session gets it with `hivemind work show`, as the result of a tool. Whoever can hand over work on the web would else take works from the sessions of the computer, and the computer cannot tell who that was. The server has that text and can go by it without the computer.

Cost:

- A person who starts a session in the background with "take over move-the-button" has to write it once more in that session. The same holds for the first message after `/clear` in a session in the background, whose file is new.
- `claude --bg --resume` with a text goes on with a conversation, and that text is not its first message. It counts, whoever gave it. So does a text that a program gives to `claude` at a terminal. `hivemind` cannot tell either.

### The conversation is found by the id of the session alone

`hivemind` looks into each folder of `projects` for the file with the value of `CLAUDE_CODE_SESSION_ID`. It does not work out the name of the folder.

| What happens to a session | Its id and its file |
| --- | --- |
| It is resumed | The same id and the same file, which goes on. Seen with `claude -p --resume`, and stated by the documentation for `claude --resume <id>` |
| `/clear` | A new id, and a new file. The variable has the new id in the next command. The file before stays as it is. Seen |
| It is branched, or resumed with `--fork-session` | A new id, and a new file that holds the messages so far. Seen with `--fork-session` |
| `/cd` moves it to another folder | The same id. The file goes into the folder of `projects` for the new place, by the documentation. One id on the Mac of the trials has a file in two folders |
| Its conversation is shortened | The messages stay in the file, before the summary. Read in the files of long sessions |
| `hivemind` started it | The id of Claude Code, as in each other session. The identifier of the work is its name at the server alone |

Reason: the name of the folder is made from the folder in which the session began, or in which it is after `/cd`, cut and with a hash when it is long, or it is the one that `CLAUDE_CODE_PROJECT_DIR_NAME` gives. The command runs in any folder. The id is a UUID, and one look into 565 folders took less than a hundredth of a second.

After `/clear` the works of the session before are held by an id that nobody has any more. The person writes in the cleared session that it is to take the work over, and names it. That is the way back that was missing until now.

Rejected:

- The path that Claude Code gives a hook as `transcript_path`. The commands on the record work without the hook of `hivemind`, and the path would have to be kept in a file for each session.
- To look also in the conversation before `/clear`. Nothing in the new file names it for certain, and a person who cleared it wants what stood there to be over.
- That the first of two files wins. Which of the two goes on is not said anywhere, and both are conversations of this session.

Cost: Claude Code keeps no file when it was told so with `CLAUDE_CODE_SKIP_PROMPT_HISTORY` or `--no-session-persistence`, and none for a session at a terminal that was started inside another one. After `claude --continue` the variable can hold another id than that of the conversation, by the documentation. In each of these cases the command says that it found no conversation, and nothing can be taken over there. A branch holds the messages of the session that it came from, so both can give the same words.

### The words have no age

A message counts for as long as it stands in the file, also when it was written before the session took the work, lost it, or was resumed.

Reason: the server is asked for a work and knows no time of the words, and the function of the record takes none. The earlier commands have no limit either. Which time would be right depends on what the person meant: a session can work for hours before it comes to the work that it was told to take over.

Rejected:

- Only the latest message. A person writes on while the session gets to it.
- That words count once. The computer keeps nothing of these commands, and a command whose answer was lost has to be given again with the same words.
- The time of the message beside the words, so that the server refuses words that are older than the hold of the other session. It would close the case that the cost names. It compares the clocks of two machines, and the function of the record would need a new rule. A field can come later without a break, because a server passes over one that it does not know.

Cost: a session whose work was taken over by another one can take it back with old words. The line for `not-holder` therefore does not name `--said`, and the one for `held` says that a person asked for it.

A message that the person took back, by going back in the conversation, stays in the file and counts.

### A work of another person is taken over like one of the same person

The server takes a work over also from a session of another person, when both belong to the place of the work. The computer cannot tell whose work it is, and does nothing differently.

Reason: the record of an organisation is one that its people share, and the function of the record takes over each work that is held, whoever holds it. The case is the one of the section Why: the person of the session that is gone may be away too.

Rejected: a word of a refusal for the work of another person. The other person would have to be reached for a work whose session is dead.

Cost: that person is not asked and not told. The record keeps the words, the earlier holder and the time.

### The lines say what a person can do

| Where | Text |
| --- | --- |
| `held` without `--said` | ``Another session holds the work, 0a1b2c3d on ada-laptop, silent. This session does not hold it. When a person asked in this session to take it over, by the name of the work, `--said` takes it over with these words.`` |
| `held` with `--said` | `Another session holds the work, 0a1b2c3d. This session does not hold it. The server did not take it over for the words of --said.` |
| `no-words`, `name-not-said` | `Another session holds the work, and the words of --said do not hold its name. A person asks for it in this session by the name move-the-button.` |
| The words were not found | `Nothing was sent. No message that a person wrote in this session holds the words of --said. Give them as the person wrote them. A person can ask in this session to take over move-the-button, by that name.` |
| No conversation | `Nothing was sent. No conversation of this session was found in /home/ada/.claude/projects, so nobody can tell what a person wrote in it.` |
| A file or a folder that cannot be read | `Nothing was sent. The conversation of this session could not be read: /home/ada/.claude/projects/-srv-projects/f06b9564-ce5c-4a33-83f4-94fa9bf3be6f.jsonl: Permission denied (os error 13)` |

Each stands behind the words that such a line has today. A text of the option is not repeated, as in the lines on words that cannot be read. The line for words that were not found ends with what the session can ask of the person, because a session that is only refused tries other words.

The line for `held` without `--said` names the option, because a session reads it at the moment at which it needs it. Rejected: to name it in the `README.md` alone. A session that knows no way round begins the work a second time under another name.

### A server and a program of different ages

| Program | Server | What happens |
| --- | --- | --- |
| Before this unit | Takes works over | Sends no words, and is refused with `held` as before |
| With this unit | Knows no taking over | Passes over `said`, refuses with `held`, and the line says that it did not take the work over |
| With this unit | Refuses a field that it does not know with another status | The command says that it is not known whether the record was written |

So neither has to come first. The spec of the one server that is built says that it passes over fields that it does not know.

### A command that is given again

The second claim with the same words finds the session as the holder and is answered as the first. When a third session took the work in between, by the words of its own person, the second claim takes it back. That is the case of the decision "The words have no age", and it lasts as long as a session gives a command again.

### No model and no proof

The second filed design has none for these commands, for reasons that hold here: one request without a state on the computer, and a server that decides in one transaction. Whether words stand in a text is a comparison of texts, and the scenarios break each rule of it alone.

## Open

### A work that was handed over, while the heartbeats of its session come

This is outside of the unit. A person handed a work over on the web, a computer started a session for it, and that session lives. Another person, or the same one, asks a session to take that work over by its name. The server decides what becomes of it, and the spec `requests-to-the-server` says that this is its own decision. No requirement of this unit hangs on it: a server that does not take the work over answers `held`, for which `hivemind` has a line, or a word of its own, which `hivemind` prints. The design of a server that is built to this contract holds the decision. What was found for it:

| Option | What a person sees | What speaks for it | What speaks against it |
| --- | --- | --- | --- |
| A. The work is taken over like each other one | The page shows the session that took it. The first session works on until it ends by itself | A person asked for this work by its name. A heartbeat says that the process is there and not that it gets on, so a session that waits for an answer sends them for days. The server takes a work that a person's living session holds in the same way. The function of the record does it so today, and the server answers the steps and the heartbeats of a computer that lost its work with 409 already | Two sessions change the same thing for a while, and both can open a pull request. The first is not told, and its pull request is not shown |
| B. It is refused while heartbeats come | The line says that the session lives, and the work can be taken over once it ended or fell silent | Never two sessions at once on one work that was handed over | A session that hangs can be ended only at its own computer. A person who sits at another one waits. The record needs a rule that its function does not have, and a word for the refusal |

A server can also refuse with `held`, without a word of its own: the line then says that the server did not take the work over, and not why. With A, and with that, nothing of this unit changes. With a word of its own for B, the tables of "The server refuses a command with 409 and a word" and "A command that the server refused says why and what the session can do" get one row each in a later unit, for a word such as `session-lives`; until then `hivemind` prints the word as one that it does not know.

## Details

### The modules

| Module | What it has |
| --- | --- |
| `conversation` | New. The files with the id of a session under `projects`, and whether a message of a person in them holds words |
| `message_of_a_person` | New. The two forms of a line, its texts, and the first message of a session in the background |
| `field` | New. A field of an object that can be missing or have another form, which counts as none. `record_of_works` has it today for the fields beside a refusal |
| `words_on_the_record` | The option `--said` of `claim` |
| `record_of_works` | The field `said`, and the refusal for words that do not name the work |
| `session_of_a_command` | The id of Claude Code beside the name for the server. Today it gives the one or the other |
| `command_on_the_record` | The look into the conversation before the request, and the lines above |
| `main` | The folder of Claude Code, which it finds for the hook already |

A command names the first of several faults in this order: the words, the form of the name, the session, the settings and the key, the conversation. The conversation comes last because it is the longest to read.

The file is read line by line, and a line is read as JSON only when it holds the word `human`. The reading stops at the first message that holds the words. The largest file on the Mac of the trials has 743 megabytes. `grep -c` for that word went through it in 3.9 seconds the first time and in 0.1 seconds when the system still had it in memory. 6,107 lines have the word. A release build of `hivemind` went through a file of 743 megabytes that was written for the trial, with about 7,200 messages of a person and without the words, in 0.34 seconds when the system had it in memory. The command holds no lock, and passes over a last line that Claude Code is writing at that moment.

A message is in the file before the command runs that it asks for. In a trial a command counted the messages of the person in its own conversation, and found the one that asked for it, and a second one that was typed while it worked.

### The `README.md`

The section on the record of works gets `--said` and says these things:

- A person asks in the session itself, in words that hold the name of the work. "Yes" to a question of the session is not enough.
- The words go to the server and stay in its record. The rest of the conversation does not leave the computer.
- In a session that was started in the background the person opens it and writes there.
- The session from which the work was taken is not told. End it when it still runs.
- After `/clear` the works of the session before are taken back in this way.

## What the server has to have

For a person who builds a server. The spec `requests-to-the-server` has the form, and its Purpose what a server does with a work that is taken over. This is what stands behind them.

1. `said` in the body of `claim`, a text that can be missing. No address and no right is new, but for the right to call the function that takes a work over.
2. The claim first, and the taking over only when the claim was refused with `held`, both in one transaction in which nobody else changes the work. The function of the record looks at the words before the state, and refuses an open work with `open`. When it does that because the work was released in between, the claim is to be done again.
3. The words `no-words` and `name-not-said`, with 409 and in the place of `held`. A holder beside them is not read. The function finds a name also inside a longer one, and the spec does not.
4. The words, the earlier holder and the time in the record. The function writes them as an event.
5. The order of the refusals: the session, the place, the name and the state of the work before the words.
6. A decision on the work of the section "Open", in its own design.
7. A sentence where the server says who reads the record: the words of a person in `said` belong to it.

## How it is to be checked

- The scenarios, against a server of the test and with conversations that the test writes.
- `hivemind work claim` with `--said` from a session of Claude Code at a terminal, once for words that a person typed there, once for words that the session made up, and once after `/clear`, against a server that takes works over.
- The same once in a session that `hivemind` started and that a person opened.
- One conversation of Claude Code on Linux, read for the same marks.

## Risks

- The marks are those of Claude Code. A version can set `human` for something that no person wrote, as it does for `claude --bg`. The table of the lines above is to be read again when Claude Code changes.
- A session can write into its own conversation file, or start `claude` at a terminal and type there. The check is made against a session that is mistaken, and not against one that cheats.
- The name of a work can be a common word, such as `button`. A message that uses the word for something else then holds the name.
- The words of a person can hold a secret. `hivemind` sends what the option holds and looks for none in it.

## Not verified

- Nothing of this was tried on Linux: neither the folder, nor the marks, nor a resume or `/clear`. The documentation gives one place for all systems.
- One version of Claude Code was tried, 2.1.358, on macOS. The files of the 30 days before, whose oldest version is 2.1.332, have the same two forms by a count of their lines.
- What the first message after `/clear` in a session in the background has as its marks was not tried.
- `/branch`, `/cd`, `claude --continue`, `claude --bg --resume` with a text, and the reply that a person writes in the list of sessions without opening one, were not tried. What stands here of the first three is what the documentation says.
- Sessions of an editor, of the desktop app and of another device were not tried. The files hold a few messages of a person from a session that was driven from another device, with the mark. For the others nothing was seen.
- That the message which asks for a command is always in the file when the command runs was seen in one trial, with two messages.
- How long the command takes with a file of 743 megabytes that the system does not have in memory was not measured, and neither was one with a real conversation of that size.
- What stands here of the server was read in its specs, its functions and its code. No request was sent to it.
- How often a session gives words in another form than the person wrote was not counted.

## Scenario review

11 requirements and 56 scenarios were searched. The run returned 129 clauses, 19 of them not shown or shown in part, and 7 behaviors.

Ended: 2026-12-29T17:23:26Z

Cut:

- "A message counts when Claude Code marks it as one of a person" of `holding-work` held a second behavior, that the text with which a session in the background was started does not count. It was split off as "The text that started a session in the background does not count".
- "The text with which a session in the background was started" showed two alternatives, the text of the start and a later message. It was split into "The text of the start" and "A person who opened the session" under the new requirement.
- "The first message of a session at a terminal" was written, because the alternative of a first line without `sessionKind` had no scenario of its own.
- "What others wrote" was reworded: it named the marks `isMeta` and `isCompactSummary` and the result of a tool without saying whether the line has `origin`.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A value of `--said` that begins with a hyphen | | "Words of a person that look like an option" |
| The look into the conversation while the session holds the work already | | "Words that nobody wrote" |
| "Without `--said` it reads no conversation" | | "A claim without words", with a named pipe |
| "Fields that are not named here change nothing" | | "Fields that this spec does not name" |
| An empty `CLAUDE_CONFIG_DIR` | | "Another folder and other places" |
| The reason beside a path that could not be read | | "A conversation that may not be read" |
| "nobody can tell what a person wrote in it" | | "No conversation" |
| Words that end inside a longer name are found, and a work is taken over that the person did not name | "They do not begin or end inside a run of ASCII letters, digits and hyphens of the text", new | "Words that begin or end inside a longer word", "Words beside other characters" |
| A server finds the name inside a longer one in `said` | "A name inside a longer one [...] does not stand there", new in the Purpose of `requests-to-the-server`, and the row `name-not-said` | None. It is a duty of a server, which the scenarios of the computer do not show |
| The text of the start counts when Claude Code put a line in before it | "The first message of a person in a file does not count when its line has `"sessionKind":"bg"`", reworded | "The text of the start" |

The sentences on the name follow from "by the name of the work" in the proposal, and the one on the start from "The text with which it was started does not count".

Asked:

- none

Dropped:

- `list` prints the works: shown by "Works in each group" of `holding-work`. That each but `list` takes the two options on the organisation: shown by "Each command with each option".
- `start` with a request and without a part, and `open` with two parts: shown by "A new work with its request" of `requests-to-the-server`.
- "A claim without `--said` goes on as before": shown by "A claim without words".
- The form of a name in the path: shown by "Names" and "Words that are no name" of `holding-work`. The body of `note`: shown by "A note with every field". `said` is never empty: shown by "Faults of the words of a person".
- The column "Why" of the refusals: it says what a server means by a word, and this repository has no server.
- That the fields `work`, `organisations` and `holder` are read: shown by "Each refusal" and "Refusals that speak of an organisation" of `holding-work`.
- A text that Claude Code put into the text of a person counts: allowed by "What stands there is one text". The section "What a person wrote is what Claude Code marks as written by a person" has the count.
- A program starts a session at a terminal with the words, and a session writes a file with its own id: nothing in the files tells either from a person. The proposal names both now among the costs.
- The server takes a work from a session of another person: allowed now by a sentence in the Purpose of `requests-to-the-server`, by the decision "A work of another person is taken over like one of the same person".

Not searched: the 4 scenarios and the sentences that this review added, and the 8 scenarios that it reworded.
