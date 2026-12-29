# Answer a question on the web

## Why

A session that was started for a work stops when Claude Code asks for a permission, and nobody sits in front of it. On the web such a session looks like one that works: its heartbeats go on, and no step comes. The person who handed the work over has to go to the computer, open the session there and answer.

## What Changes

- While a session that `hivemind` started waits at a question for a permission, the server knows it. The computer tells the question when it is asked, and its end when nobody can answer it on the web any more.
- The new key `answers` of the settings has the computer tell the server also what is asked, and take the answer that somebody gives on the web. `allow` or `deny` decides that one call. Without the key, and with `false`, the server gets the identifier of the question alone and no answer is asked for.
- Only the settings file on the computer turns `answers` on. Nothing that the server sends does.
- The question stands at the terminal of the session all the while. Whoever answers first decides, there or on the web.
- Without an answer that `hivemind` can read, it decides nothing: when nobody answers, when the server cannot be reached, when the answer has another form, and when somebody allows an input of which the server got a part alone.
- `hivemind` gives Claude Code the hooks for this when it starts the session, with the option `--settings`. It changes no settings file of a person.
- A session gets no hooks when `agent` is another program than `claude` or holds `--settings` already, because Claude Code takes one `--settings` alone, or when the path of `hivemind` is no text in UTF-8. It starts as before. `hivemind hook show` says whether the settings of `hivemind` let the sessions of works tell their questions, and why not.

## What it costs

- With `answers` on, whoever may answer on the web, and whoever controls the server, can allow each call for which a session asks. The rules of Claude Code that deny a call still hold.
- With `answers` on, what is asked leaves the computer. A command or the text of a file can hold a password.
- A process of `hivemind` runs for as long as a question is open, and asks the server about every 5 seconds unless the server names another time.
- Claude Code starts `hivemind` once more after each call of a tool in such a session, because nothing else tells of a yes at the terminal.
- After a yes at the terminal the question stays open on the web until the command ended. An answer that is given on the web meanwhile changes nothing. When the command ran with another input than the one that was asked, or `hivemind` could not write down that it ran, the question stays open until the session ends or 24 hours are over.
- A question that is open for 24 hours ends on the web, and stays at the terminal.
- The end of a question can be missing for good: when the server took it at none of the last tries of the watcher, and when the watcher was killed after the session had told the end of its work. The server then goes by the heartbeats, which stop as well.
- Of two equal questions in one prompt, one can stay open on the web after its command ran, also when somebody said no to the first at the terminal and yes to the second.
- In rare orders of two equal questions that wait at the same time, one can end on the web while it still waits at the terminal.
- A choice between options and the approval of a plan are told as questions and cannot be answered on the web.

## What speaks against it

- A person can write rules into the settings of Claude Code that allow what a work needs. Each such rule holds for every later call, also when nobody looks. An answer on the web holds for one call that somebody read.
- The app of Claude Code can answer a question of a session on another device. It needs the account of the computer's person, and the person who handed the work over can be somebody else.

## Not in this change

- an answer that holds for more than one call
- the answer to a question with options, and the approval of a plan
- the questions of a session that a person opened
- the questions of an agent other than Claude Code
- the question of Claude Code about the network of a command in its sandbox, for which it runs no hook
- what the web shows, who may answer there, and what the server keeps
- a sign in `hivemind session list` that a session waits
- a release

## Capabilities

### New Capabilities

- `questions-of-a-session`: the hooks that a session gets, how a question is told, answered and ended, and what is kept of it.

### Modified Capabilities

- `requests-to-the-server`: the three requests of a question.
- `settings-of-a-computer`: the key `answers`.
- `sessions-of-a-work`: the two arguments that Claude Code gets.
- `hook-of-claude-code`: the line `questions` of `hivemind hook show`.

## Impact

- `crates/hivemind-rules`: one function with its proof.
- `crates/hivemind`: the command line with `hivemind question ask` and `hivemind question settle`, the settings, the start of the agent, the requests, the watcher, `hivemind hook show`, and new modules for the hooks, the questions and their files.
- `models/`: a fifth model, of the questions.
- `.github/workflows/checks.yml` and `proofs.yml`: the fifth model and the new function.
- `README.md`: the two commands, the key `answers` with what it opens, the line of `hivemind hook show`, and the sentence that nobody answers a question of a session.
