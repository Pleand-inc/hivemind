# Design

## Context

A session of a work is a session of Claude Code in the background. At a call that needs a permission it waits until somebody opens it and answers. The watcher sends its heartbeats meanwhile, so the server cannot tell it from one that works.

After this unit one question goes on in this way:

1. The run started the session with three hooks. Claude Code asks for a permission and runs `hivemind question ask <identifier>`, which stays for as long as the question is open.
2. The hook writes down that it has a question, and tells it to the server.
3. While `answers` is `true`, it asks the server every few seconds for an answer. An `allow` or a `deny` it prints for Claude Code, and ends.
4. When somebody says no at the terminal, Claude Code ends the hook. When somebody says yes, the call runs, and Claude Code runs `hivemind question settle <identifier>`, which writes that down. The hook sees it and ends.
5. The watcher of the session sees that the hook of a question is gone, and tells the end.

What holds from before and is not opened here: the computer asks outward only, over HTTPS with its key; what decides is on the server and in its database, and the program tells, asks and hands over; no program of `hivemind` stays up when no session lives.

## What Claude Code does

Tried on 2026-12-29 with Claude Code 2.1.358 on macOS 27.2.1, with a hook that was a script of the trial and was given with `--settings`, one run of each case. The sessions were ones of `claude --bg`, and for some of the answers at the terminal one that was opened there. The computer was under a load of more than 150.

| What was done | What came of it |
| --- | --- |
| The hook printed `allow` or `deny` | The call ran, or did not run, and the question at the terminal closed |
| The hook ended with 0 without an output, in another case with 1 and a line on its standard error | The question stayed at the terminal |
| Somebody said no at the terminal, the session was stopped, or the time of the hook was over | The hook got the signal 15 |
| A hook went on after the signal 15 | Four hooks in four sessions wrote their last line 1.3 to 1.5 seconds after it and were then gone |
| Somebody said yes at the terminal | The hook ran on. `PostToolUse` came with the same `prompt_id`, tool and input when the command had ended. An answer that the hook printed after that changed nothing |
| A second hook for the same event printed `allow` at once | The first one ran on, as after a yes at the terminal |
| The hook had a time of 86,400 seconds | It ran for 623 seconds, until the session was stopped |
| The hook had a time of 1,800 seconds, and printed `allow` after 668 | The call ran |
| The hook had no time in the settings | It got the signal 15 after 599.8 seconds, and the question stayed at the terminal |
| Two equal calls stood in one message | Two hooks ran with the same `prompt_id` and the same input. The two `PostToolUse` differ in `tool_use_id`, which `PermissionRequest` does not have |
| The process of the session was killed with the signal 9 while the hook waited | The hook ran on, with the process 1 as its parent. A new process of the session was there within 19 seconds, had the hooks of `--settings` and asked the same question again. Neither that `PermissionRequest` nor its `PostToolUse` had a `prompt_id` |
| A subagent asked | The hook ran, with `agent_id` and the same `prompt_id` in both events |
| `AskUserQuestion` | The hook ran. The input of `PostToolUse` had `answers` and `annotations` beside what the input of the question had |
| `ExitPlanMode`, and the hook printed `allow` | Nothing: the question stayed at the terminal |
| `--settings` was given twice | The last one counted, and the first was dropped without a word |

Tried again on the same day with the program itself, in five sessions and with a server of the trial on the same computer: an allow and a deny of the web, a yes and a no at the terminal, a yes there with a no on the web while the command ran, `answers` turned off, a session that was stopped at a question, and one whose process was killed there. Each did what this table and the specs say, but for one thing: the new process of the killed session asked for another call, and not the same one again.

The documentation ([hooks](https://code.claude.com/docs/en/hooks), read on 2026-12-29) says that a hook which ends with 2 decides nothing at this event, that an `allow` for `AskUserQuestion` and `ExitPlanMode` needs a changed input, that a rule which denies a call holds against a hook, and that no hook runs for the question about the network of a command in a sandbox.

## Decisions

### The hooks are given at the start of the session, with `--settings`

The two arguments stand right after the name of the program. `hivemind` looks at three things to know whether it may add them: the file name of the program is `claude`, no other word of `agent` is `--settings` or begins with `--settings=`, and its own path is a text in UTF-8. JSON holds no other path, and a session without the hooks is worth more than none.

Reason: the hooks belong to the sessions that `hivemind` starts and to no other one, and they carry the identifier of the work. A process that replaces that of the session has them too. The place before the words of the person holds whatever these are: an option that takes several values, or `--`, would swallow an argument that came after it. The path in the hooks is the one that `hivemind hook add` would write, with a link left as the link, because a session can live through an update.

Rejected:

- The settings file of the person, as for the companion. The hook would run in each session of the person and would have to find out whether it is one of a work.
- To read the `--settings` of the person and join the two. `hivemind` would have to know how Claude Code joins settings, and read a file that may hold secrets.
- A setting that says whether the hooks are given. The three things that decide it can be read from `agent` and from the path.
- A line on the standard error of a run. A companion starts most sessions, and nobody reads it there. `hivemind hook show` says what holds, before a session is started and after.

Cost: a program with another name that starts Claude Code gets no hooks. A setting of Claude Code that turns hooks off is not seen by `hivemind`, which then says that the questions are told.

### `answers` is one key, and it is off

`true` lets the text of a question out and an answer in. The hook reads the settings before each request, and once more when an answer arrived. An answer counts only when `answers` is `true` at both times, and only from the server that took the question with its text. While the settings name another server, the hook sends nothing: that server never got the question, and an `allow` of it would be one for something that nobody there read.

The server that took the question is told from another by its address as the settings write it. An address that differs by a last slash alone is another server. No reason was recorded for comparing the text and not the place that it names. Cost: who rewrites the address while a question waits gets no answer of the web for that question, and answers it at the terminal.

Reason: whoever takes over the server could otherwise run commands on the computer without its person having opened that way. Both halves are one key, because an answer to a text that the web does not show would be given blindly, and a text without an answer would only leak.

With `false` the server still hears that the session waits. Reason: that is what the web lacks today, and an identifier that was made at random says nothing.

Rejected: two keys, and a list of the tools that may be answered on the web. The rules of Claude Code already say which call needs a question.

Cost: with `answers` the server can do more than before. Until now a work had the rights that the settings of the agent give, and now somebody on the web can add to them, one call at a time. The rules that deny a call stay the bound.

### What no one decided stays undecided

One place turns the answer of the server into a decision. It gives `allow` for the text `allow` when the input was not cut, `deny` for the text `deny`, and nothing for everything else. Nothing means that the hook prints nothing and asks again.

Reason: Claude Code takes silence as no decision, so a fault, a crash and a program that was deleted leave the question at the terminal.

An `allow` for a cut input is passed over although the server is to offer none. Reason: what the person did not see, the person did not allow, and the computer is the last place that knows it.

A denial carries one fixed sentence for the session, and no word from the server. Reason: a text from the web would get into the session as an instruction that nobody marked as such.

### `AskUserQuestion` and `ExitPlanMode` are told without their text

Reason: the first asks for a choice. For the second the trial showed that a yes of a hook does nothing, so the web would say that a plan was approved while the session goes on waiting. An answer that cannot be handed over is not asked for.

Rejected: to give `ExitPlanMode` its input back as a changed input, which the documentation names as a way. A yes to a plan also changes the mode of the session, and so allows more than one call.

### The watcher tells each end, and the hook tells none

The hook holds a lock for as long as it runs. The watcher looks every second whether a question of its work has a hook that holds its lock. When it has none, the question ended, and the watcher tells it.

Reason: a hook that gets the signal 15 has about 1.4 seconds, and a request can take 10. A hook that gets the signal 9 has nothing. The operating system frees the lock in each case, so one way holds for all. And the hook that hands over an answer has to end before Claude Code goes on, so a request in it would hold the call back.

The watcher itself can die. Then the next run starts another one, as before this unit, and that one tells the ends that wait. Until then the server gets no heartbeats either, so it does not count the question as open for long.

Rejected:

- The hook tells the end after the signal 15. It is a second way beside the watcher, which is needed for the signal 9 all the same, and it would be cut off when the server is slow.
- A process that the hook starts to tell the end. It would be a third kind of process that nobody watches.
- The end at the next look of the watcher, up to 10 seconds later. The person on the web waits for the end to see that the answer arrived.

An end that is not taken holds the others back until the next heartbeat, so that a slow server does not delay the heartbeats. The one that was tried the longest ago goes first, so that none holds the others back for good.

The watcher keeps in its memory which ends the server answered, beside what it writes into the files. Reason: it looks every second, and with a file that cannot be written it would send the same end each time. Cost: a watcher that is started later knows the files alone, and tells such an end once more. The server takes an end that arrives twice.

Cost: an answer shows as handed over up to about 3 seconds after the hook ended, and 10 seconds later than that when the watcher waits for another answer. The watcher wakes every second and reads one folder. When the watcher was killed after the session had told the end of its work, no run starts another one, and the ends are missing. To start one for them would change when a session is watched, for a case that takes a signal 9 and that the missing heartbeats show all the same.

### An end says what was handed over

The hook writes `allow` or `deny` into its file after it printed the decision, and the watcher reads that file. A hook that was ended between the two, or that cannot write its file any more, leaves `null`.

Reason: a wrong `null` says less than what happened, and a wrong `allow` says something that did not happen.

When a call ran for a question that was denied, the watcher tells `null` as a second end. Reason: somebody had said yes at the terminal, and the web would say of a command that ran that it was denied. The other way round, a no at the terminal at the same moment as an `allow`, is not seen: no event of Claude Code tells it.

### A hook waits for a day

The time of the hook is 86,400 seconds. Claude Code ends the hook after it, and `hivemind` counts no time of its own. The question then ends for the web and stays at the terminal.

Reason: a work that was handed over in the evening can still be answered in the morning. That a hook runs longer than the 600 seconds of the default was tried, with an answer after 668 seconds, and for 623 seconds with this number.

Rejected:

- A week. Nothing was tried with a number above a day, and a work that waited a day has a person who does not look.
- No number. Then the 600 seconds hold.

Cost: whether the hook lives until the end of the day is not known. When it does not, the question ends earlier on the web, by the signal 15.

### Equal questions are counted and not told apart

Nothing in the events says which of two equal calls ran. So the calls that ran are counted: for a question that the web allowed, then for those without an answer while one of them is open, then for one that was denied, then for those whose hook ended without an answer. The open ones end together when as many calls counted as there are questions without an answer, whether their hooks still run or not. When the web answers one of them, a call that counted for them goes with it, so that the others are not ended by a call that may have been that one's.

Reason: which of the two runs makes no difference to anybody, since their inputs are the same. What counts is that a question which still stands at the terminal is not taken from the web. One that ended and still shows costs an answer that changes nothing.

`tool_use_id` is written down beside a call that ran, so that a call which is told twice counts once. A call without it counts under an identifier that is made at random, so that its question ends all the same. Told twice, such a call counts twice, and can end an equal question that still waits.

The files of the equal questions for which one call counts are written one after the other, and the first that cannot be written ends the writing. The count then stands in some of them and not in the others. No reason was recorded for this and against a way that writes all or none. Cost: when it was the last call, the questions whose file was not written stay open on the web until the web answers them, another equal call ran, or the session ends. When a hook could not take the call that goes with its answer out of the other files, the next call can end, with three equal questions or more, one that still waits. No test shows either, and the model writes all the files at once.

Rejected:

- The first of the open ones ends with the first call that ran. It could be the one that still waits, and then nobody on the web could answer it.
- To find the call in the transcript of the session. Its form is not documented.
- To count for the open ones alone. A hook can end while its question stays at the terminal: by the signal 9, by a server that refuses the question, and at the end of the day. The call of that question would then end the other one on the web, which still waits. The model shows it with `countsTheOpenQuestionsAlone`.

Cost, with two equal questions that wait at the same time:

- When one was answered at the terminal, both show as open until the other call ran too.
- When the web denied one after its call had begun, the call counts for the other, which then ends on the web while it still waits at the terminal. The same happens to the other when the hook of the one ended before it wrote its file.
- When the call of one had run and the web then denies the other, the end of the denied one says `null`, and the one that ran shows as open until the session ends.
- With three, two `hivemind question settle` that write in the other order than their calls ended can end one that still waits.

Cost, with one equal question after the other in one prompt:

- When somebody said no to the first at the terminal and yes to the second, the second shows as open after its call ran, until the session ends. Its hook goes on asking, and an answer from the web changes nothing. The same holds when the process of the session was killed twice at the same question, because neither event has a `prompt_id` then.
- When somebody said no at the terminal in the moment in which the web allowed the first, the call of the second counts for the first. The second shows as open, or keeps the end `deny` although it ran.

### The text of a question is in no file

The hook reads the event, keeps the input in its memory until the server took the question, and drops it. With the identifier alone it drops it before the first request, and when `answers` is turned off before the server took the question, at that moment. What the two hooks have to compare is a digest of the prompt, the tool and the input with SHA-256.

An event without an input, and one whose input is `null`, is told with the input `{}`. Reason: the server refuses an input that is an empty text with 400.

Reason: a file would have to be protected, removed and explained. What the hook could not tell before it ended needs no text later, since only the end is told then.

`~/.hivemind/questions/<identifier of the work>/` holds one file for each question, for its person alone like the rest of the folder:

```json
{
  "digest": "b1946ac92492d2347c6235b4d2611184b1946ac92492d2347c6235b4d2611184",
  "asked": 1798522437067,
  "state": "open",
  "calls": [],
  "told": null
}
```

- `state` is `open`, `allowed`, `denied` or `ran`. A file with `open` whose hook holds no lock is a question that ended without an answer.
- `calls` holds the `tool_use_id` of the calls that counted for it.
- `told` is what the last end said that the server answered: `"allow"`, `"deny"` or `"null"`, and `null` before the first.
- The two hooks and the watcher change these files while they hold one lock of that folder, for as long as a file is written and for no request.
- Nobody sees a file before its hook holds its lock. The watcher would else tell the end of a question before the question.
- Who writes a file changes what stands in it at that moment. The watcher that writes `told` as it read the file before its request would take away a call that counted meanwhile, and the end `deny` of a call that ran would stay.
- `hivemind question settle` alone decides whether questions end by a call. The hook that writes `allowed` or `denied` takes the call that goes with it out of the other files in the same turn of the lock.
- A call ran at the moment at which its `hivemind question settle` started. A question whose `asked` is later is none that it counts for.
- `hivemind question settle` waits at most 5 seconds for that lock, and then ends with 0 without counting. That is within the 10 seconds after which Claude Code ends it; why it is 5 was not recorded. Cost: the session goes on up to 5 seconds later, and the question of that call stays open on the web, as when the file cannot be written.

The folder goes when the watcher ends because the session is gone. When the watcher was killed and the session had told the end of its work, no run starts another one, and the folder stays. It holds no text.

Rejected: the record of the work. A run and the commands rewrite it, and the hook would have to wait for their turn, up to 60 seconds.

### A question asks no turn

The hook and the ends go beside the lock of the telling. Reason: a run can hold it for 30 seconds while it starts another session, and a question has nothing to do with the order of the steps. The server takes a question before `session-started`, because a run may still be telling that step.

### 5 seconds between two requests, unless the server names another time

Reason: the person who answers on the web sees within a few seconds that it worked. With 24 hours it is 17,280 requests for one question that nobody answers, and the server can stretch it with `Retry-After` up to an hour. The same pause holds after a fault.

Rejected: a request that the server holds open. The computer gives a request up after 10 seconds, and a server that is made of short calls cannot hold one.

### A server that refuses a question ends it

After 400, 404 and 409 the question ended for the computer, the hook ends without a decision, and the session waits at its terminal as before this unit. A server that does not know questions answers in this way too.

Reason: 409 says that the work is no longer one of this computer, 400 that the server will not take this question in this form, and 404 that it knows no such path. The same request would get the same answer. A name of a tool that is empty or longer than 200 characters is therefore not sent at all.

Cost: a 404 that a server gives by mistake, such as during a change of its version, takes the question from the web for good.

### `hivemind question ask` and `hivemind question settle`

`question` stands beside `work` and `session` as the thing. `ask` asks the server, and `settle` says that the call of a question ran. The help says of both that Claude Code runs them and that a person has no need of them.

## Details

### The modules

| Module | What it gets |
| --- | --- |
| The hooks of a session, new | Whether `agent` can be given them, why not, and the JSON. The start of the agent and `hivemind hook show` ask it |
| The event of a hook, new | The prompt, the tool and the input of an event, and the digest |
| The questions of a work, new | The files, the lock of a hook, the counting of the calls, and which end has to be told |
| The asking, new | The telling and the asking of one question, with the pause between them, and what ends it |
| The settings | `answers` |
| The agent | The two arguments |
| The requests | The three requests, and the first `GET` |
| The watcher | The look every second between its looks every 10 seconds. The ends that wait go before the heartbeat and count as something to tell when the session is gone |
| `hivemind hook show` | The fourth line |

### What the hook does while it waits

| What it finds | What it does |
| --- | --- |
| The process of its session is gone | Ends without a decision |
| Its file does not say `open` any more | Ends without a decision |
| The time of the next request came | Reads the settings and the key, and sends it when both can be used and the server is the one that took the question |
| An `allow` or a `deny` | Looks once more at the settings, and at its file under the lock, prints the decision, writes `allowed` or `denied`, and ends |
| 400, 404 or 409 | Ends without a decision |

## What the model is to show

A fifth model, `models/questioning.qnt`: one session that can be killed, replaced and stopped, with two equal questions, or one that is cut beside one that is not; a person at the terminal; the web; a server that can lose a request or an answer; `answers` that is turned on and off; a hook for each question, and a watcher, each of which can be killed at any point.

| Promise | The safeguard whose absence breaks it |
| --- | --- |
| `allowsOnlyWhatTheWebAllowed`: when a hook hands over `allow`, the web gave it to this question, for a text that it got whole, while `answers` was `true` | The one place that makes a decision, and the reading of the settings before each request and after each answer |
| `decidesOnce`: no answer is handed over for a second question | The identifier that is made anew for each question |
| `endsNoQuestionThatIsOpen`: the server hears no end while the hook of the question runs | The lock of the hook |
| `tellsNoQuestionAfterItsEnd`: a computer sends neither the question nor a `GET` after it sent an end | The lock of the hook, and that the watcher alone tells ends |
| `leavesNoQuestionOpen`: when nothing runs any more and the watcher ended by itself while the server answered, the server has an end of each question that it heard of | The ends that count as something to tell, and the look at the process of the session |
| `showsNoDenialOfACallThatRan`: when all is told, no question whose call ran, and to which no equal one was ever asked, has the end `deny` | The second end |
| `keepsAnEqualQuestionOnTheWeb`: no call that ran ends an equal question that still waits at the terminal, unless one of them was denied after its call had begun, or its hook ended before it wrote its file | The counting, also of the questions whose hook ended |

Reason for a model: four processes and Claude Code change what is known of one question, and each can stop between any two steps. The scenarios show single orders of them.

What it leaves out: the times, the text of a question, more than two questions, the end of the work, the five tries of the watcher, a second server, equal calls for which nobody was asked, a call that was counted in the files of some equal questions and not of the others, a `hivemind question settle` that did not get the lock, and a hook that ended before it wrote its file or between its writing and its end. That the watcher does not end before the hook of a process that is gone is taken as given. It rests on the times: the hook sees it within 3 seconds, and the watcher ends at its third look.

## What the proof is to show

One function of `crates/hivemind-rules`, without input or output of its own:

```rust
pub const NOTHING: u8 = 0;
pub const ALLOW: u8 = 1;
pub const DENY: u8 = 2;

pub fn decision_on(answer: u8, cut: bool, is_open: bool) -> u8
```

For every value of the arguments: it is `ALLOW` exactly when `answer` is `ALLOW`, the input was not cut and the question is open; it is `DENY` exactly when `answer` is `DENY` and the question is open; and it is `NOTHING` in every other case, also for a number that is none of the three.

Reason: it is the one rule by which something from outside lets a command run on the computer. It has no loop and no list, which is what cargo-anneal reads.

Not worth a proof: the counting of the calls, which the model is to show, and the bounds of the pause, which the scenarios show. A mistake in them costs an answer that comes late or not at all, and allows nothing.

What the proof leaves out: the reading of the answer into the number, and that nothing is printed but what the function gave. The scenarios "Another body" and "Nothing that is an answer" show these.

## How it is to be checked

- Each scenario gets a test in cargo with a server, a process of the session and events of the test. No test starts Claude Code.
- The scenarios on the edges of the pause call the function with the values, and do not wait for them.
- By hand, with a real session of Claude Code: a call that is allowed and one that is denied through a server, a yes and a no at the terminal, a session that is stopped at a question, and one whose process is killed.

## Risks

- The hooks rest on what Claude Code 2.1.358 does. When a later version ends the hook after a yes at the terminal, the lock is free and the end is told as well. When it drops `prompt_id` from one of the two events, a yes at the terminal is not noticed, and the question stays open on the web until the session ends.
- A call can run with another input than the one that was asked, such as one that a hook of the person changed. It is then not equal to its question, which shows as open until the session ends. Whether Claude Code gives `PostToolUse` the changed input was not tried.
- A person can have a hook of their own that answers questions. It decides first, and the question shows on the web until the call ended. When that call ended before `hivemind question ask` wrote its file, the question shows until the session ends.
- Each call of a tool starts `hivemind` once. For a call that nobody was asked for that took 8 milliseconds in the middle of 50 runs of a release build on a Mac, and 333 the slowest. On Linux it was not measured.

## Not verified

| What is not known | What shows it |
| --- | --- |
| Whether a hook lives for the whole 86,400 seconds | A session that waits for a day |
| An answer of the web and one at the terminal in the same moment | A trial that sends both at once, many times |
| The questions of auto mode | A session in that mode |
| Whether the hooks are there when a person opens the session again with `claude --resume` | The steps of the trial with such a session |
| Claude Code on Linux | The steps of the trial on Linux |
| Whether a person wants a day, and 5 seconds | Use |

## Scenario review

One run searched the 33 requirements and 77 scenarios of the five deltas, by reading. It returned 130 clauses, 29 of them not shown or shown in part, and 16 behaviors. The deltas hold 33 requirements and 93 scenarios now.

Ended: 2026-12-29T05:56:53Z

Cut:

- "404 and 409 to a `GET` end the question" was split from "An answer of another form answers nothing": the one goes on asking, and the other stops. "The work was lost while the question was open" went with it.
- "What a question asks is kept in no file and shown nowhere" lost the sentence on when the text leaves the memory of the hook: nothing outside the process shows it, and the design holds it.
- The reasons in "An agent that cannot be given the hooks is started as before", "A choice and a plan are told without what they ask" and "A question ends with the process of its session" were taken out: the design holds them.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The full path in the hooks; a hook that names the file behind a link | "a link there as the link" | "A link to the program" |
| An agent without the hooks: no question is heard of | | "Settings of the person, and another program" |
| Whatever else is at work, and `work-failed` | | "Something else is at work, and the taking is off" |
| Nothing that the server sends turns the answers on | | "The answers are off", with each of its answers |
| An `allow` that arrives after `answers` was turned off allows the call | "An answer that arrives while `answers` is not `true` counts as none" | "The answers are turned off while an answer is on its way" |
| The hook goes on asking | | "Nothing that is an answer" |
| A second server, which never got the question, allows the call | "or the settings name another server than the one that took the question" | "Another server is named" |
| The input of `ExitPlanMode` is not compared | | "A choice" |
| A denial ends an equal question that still waits | "When the web allows or denies one of several open questions" | "One of two is denied after a call ran" |
| The process of the session: another one with its number, and no decision | | "Another process has the number", "The process is killed and replaced" |
| No command holds an end back; an end during another answer | | "A run or a command is at work", "The watcher waits for an answer" |
| An end that is never taken holds the others back for good | "the end whose last try is the longest ago goes first" | "One end is never taken" |
| The fifth try | | "The server stays away" |
| The error of a failed call is written into a file | "the events `PostToolUse` and `PostToolUseFailure`" | "An input with a password", also for a file outside `~/.hivemind` |
| What is kept of a question | | "What the files hold" |
| A process that is gone, and the reason in the line | | "Something is missing" |
| `settle` ends with 0 whatever it met | | "A call that cannot be written down" |
| The form of the identifier | | "A question with what it asks" |
| An answer has arrived when it is whole | | "An answer that breaks off" |
| The pause after a request that was given up | | "A request without an answer" |
| Nothing of the body of the answer to an end; its `Retry-After` stops the open sessions | "neither its body nor `Retry-After`" | "An answer that holds more" |
| No `GET` after the end | | "The question was taken" |
| The settings without a key | | "Other keys are missing" |
| The form of the time of a round | | "A computer that asks" |

Asked:

- None. The behaviors that nothing written answered are settled above and in the decisions of this design: the server that may answer, the answer that arrives late, the equal question, and what follows.
- A hook that cannot write down what it handed over still hands it over, and the end says `null`: "An end says what was handed over". "What was handed over cannot be written down" shows it.
- A watcher that was killed after the end of the work leaves ends missing, and so does a server that is away at the last tries: "The watcher tells each end, and the hook tells none". The proposal names both as a cost, and "Nothing watches the session for a time" and "The server stays away" show them.
- A question stays open when its call ran with another input, or when that cannot be written down. The proposal names it as a cost, and "Other calls" and "A call that cannot be written down" show it.
- `deny` stands when the session ends before the command does. The Purpose of `requests-to-the-server` says what a server may show of it.
- The line `questions` looks neither at the key nor at the settings of Claude Code. Its requirement says so, and the proposal claims no more.

Dropped:

- A call that counts for a denied question when none is open: "A yes at the terminal and then a no on the web" shows it.
- An end that says `allow` or `deny`: "An answer of the web" shows it.
- `cut` as `true`: "The edge" of the input shows it.
- An end that is sent again when the session is gone: "The session is stopped at a question" shows it.
- These keys and no other: "A key that does not exist" of the main spec shows it.
- `null` after a denial that held, when an equal call ran later without a question: the counting allows it, and its second end now names that counting and not a yes at the terminal alone.

Not searched: the 16 scenarios and the sentences that this review added.

Ended: 2026-12-29T06:46:11Z

After the hooks were built, a third reason for a session without them came to "An agent that cannot be given the hooks is started as before" and to the line `questions` of `hivemind hook show`: a path of `hivemind` that is no text in UTF-8. The two requirements were read again, with no run beside it. Each got the scenario "A path that is no text", and no other clause of them was without one. The deltas hold 33 requirements and 95 scenarios now.

Ended: 2026-12-29T07:36:25Z

The model of the questions found an order in which a call ended an equal question that still waited at the terminal: the hook of the other one had ended before. "Equal questions are kept apart by the number of the calls that ran" counts for the questions whose hook ended since then, and was read again, with no run beside it. It got the scenarios "The hook of one of two ended" and "A call after the hook of its question ended". That a call counts for a denied question before it counts for one whose hook ended is shown by no scenario: the model has it, and the two show no difference on the web but in the end of the denied one. The deltas hold 33 requirements and 97 scenarios now.
