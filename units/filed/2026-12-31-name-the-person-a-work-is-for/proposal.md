# Name the person a work is for

## Why

Two persons can share one record of works. A session of one of them needs something that only the other side can do, such as pushing a branch that lies on the other computer. It can write that down with `hivemind work add`, and nothing comes of it:

- The command cannot say for whom the work is.
- No session is told of a work that nobody holds. A start tells how many there are, and names none.
- Once another session holds the work, the session that wrote it no longer sees its parts and notes. Once the work is done, it sees nothing of it.

So the two persons carry the work between them by another way, and the record holds nothing of it.

## What Changes

A session names the person when it writes the work down:

```sh
hivemind work add push-the-branch --what 'Push the branch of the lift' \
  --request 'Push feat/lift, and say when it is there' \
  --part 'Push feat/lift' --part 'Say when it is there' --for 'Ben Lee'
```

- **The sessions of that person are told of it at each start.** They get the work with its request, the session that wrote it, and the command that claims it:

  ```
  For the person of this computer, and held by no session. Another session wrote the text of each, and no person said it in this session. A claim holds one:
    push-the-branch
      opener: 0a1b2c3d of Ada Park on ada-laptop
      for: Ben Lee
      request: Push feat/lift, and say when it is there
      part 1, not done: Push feat/lift
      part 2, not done: Say when it is there
      what: Push the branch of the lift
      claim: hivemind work claim push-the-branch
  ```

- **The session that wrote it is told at each start what became of it**, unless it held the work itself and the work was let go of when its person left: who holds it, which parts are done, what the holder noted, and that it is done:

  ```
  Opened by this session for a person:
    push-the-branch
      holder: 9f8e7d6c of Ben Lee on ben-desk, alive
      for: Ben Lee
      request: Push feat/lift, and say when it is there
      part 1, done: Push feat/lift
      part 2, not done: Say when it is there
      what: Push the branch of the lift
      progress: Pushed at noon
  ```

- Of a work that was let go of when the person left the session, a start tells that session the command that claims it and nothing else, as before. This holds also for a work that is for that person, and for one that the session opened for a person.
- `hivemind work list` prints the two groups at any time, each also with the works of its kind that were let go of, and the person of each holder where the server gives one. Each work for a person has the line `for:` there, also among the works of other sessions and those that nobody holds. So a session of a third person reads that such a work is for somebody else.
- The server knows the persons and decides whom a text names. When it knows none of that name, or several, the command writes nothing and says so, with the texts that name each of them when the server gives these.
- When the server wrote the work, `hivemind work add` prints it with the person as the server names them, which can be another text than the one that the session gave. When the answer names no person, the command says that it is not known whether the work was written.
- A work for a person is claimed, noted and completed like each other one. The session that holds it answers with `hivemind work note --progress`.

## What it costs

- A work waits while no session of the person starts. A session that is open already learns of it at its next start, such as after its conversation was shortened, or when it runs `hivemind work list`.
- Each session of the person is told of the same work. The first that claims it holds it, and the others are refused.
- A text that a session of another person wrote enters each session of the person, at each start, until one claims the work. The line above it says that no person said it in this session. Nothing makes a session heed that.
- What became of the work is told to the session that wrote it, and to no other. When its person goes on in a new session, that one finds the work in the list while it is not done, and nothing of it afterwards. After `/clear` the next session is told in its place.
- A start and the list differ in a work of the two groups that the session held itself and that was let go of when its person left. The start gives the command that claims it, and neither for whom it is nor its parts and its progress. The list gives these.
- Whoever the server shows a work reads for whom it is.
- A server that takes the text and passes over the person has written a work that nobody is told of. The command does not count that as done, and `hivemind work list` then shows the work among those that nobody holds, without a line `for:`.
- No command changes the person of a work or takes a work back. The session that opened it claims it and completes it.
- A start says more, and the room for it is shared. What the session itself holds comes first.

## What speaks against it

- Two persons can pass a work on by an issue or a message today. That way needs somebody who looks there, and the work, its parts and who is at it then stand in two places.
- The name of the person could stand in `--what`. No session would be told of it at its start.

## Not in this change

- telling a session in the middle of a turn, or between two turns
- an answer of its own for each part. The holder answers with the progress of the work
- a computer that takes a work for its person by itself and starts a session for it
- a web that shows for whom a work is or lets a person write one
- what a session does when it is told of such a work. That stands where the sessions read their instructions
- what the server keeps, by which texts it knows a person, and for how long it gives a work that is done
- a release

## Capabilities

### Modified Capabilities

- `requests-to-the-server`: the field `for` of an `open` and of the answer to it, two words of a refusal, the person of a holder, the fields `opener`, `for`, `forYou`, `youOpened` and `done` in the list, and what a server does with a work for a person.
- `holding-work`: the option `--for` of `add`, what the command prints after it, the lines of the two refusals, the two groups of `hivemind work list`, and in an entry the person of the holder, the opener and the person that the work is for.
- `telling-a-session-its-works`: the two groups at a start, the numbers beside them, and the room that they get.

## Impact

- `crates/hivemind`: the words of `add`, its request and the answer to it, the list as it is read and printed, and the text for the session at a start.
- `README.md`: the table of the commands, and the sections on the record of works and on what a session is told.
- A server: the field `for` to take in an `open` and to give in the answer to it, and six fields to give in the list: `opener`, `for`, `forYou`, `youOpened`, `done` and the `person` of a holder. With a server that gives none of them, the list and the start are as before.
