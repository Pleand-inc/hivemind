# Let go of the works of an archived session

## Why

A person can talk with a session of Claude Code through a bridge, such as an app on another device. Such a session has no prompt at which it ends. The person archives it in the app, and its process ends with the reason `other`, which a closed terminal brings too. The hook takes that reason for no leaving, so the works stay held by a session that the person put away, until somebody has each taken over by its name.

## What Changes

- **The works of a session that was archived through its bridge are let go of, like those of a session that was left at its prompt.** The companion of the session tells the server so, most often 10 to 20 seconds after the process of the session ended. It comes later when the companion is in a round, or when the server is slow to take the sign of the end.
- **A session whose bridge was stopped keeps its works.** The bridge ends every session with it, and these come back. What tells the two apart is whether the bridge still runs after the session ended.
- **The hook keeps a note of such an end for the companion.** The note holds the id of the session. It goes when the companion has read it, and when the session begins again.

## What it costs

- A bridge that ends one session for another reason than an archive, and goes on, has the works of that session let go of too. The session is told so when it begins again, with the commands that claim them.
- A bridge that takes longer than 10 to 20 seconds to end after its sessions has their works let go of in the same way.
- A session that is archived right before its bridge is stopped keeps its works, because the bridge is gone at the second look.
- A session that is open in a second process too has its works let go of when it is archived, as with an end at the prompt of one of the two.
- A session that begins again in the second in which the leaving is on its way can be told works that it holds no more. Its next command on such a work says so.
- A session whose companion began before this version was installed keeps its works at an archive, because that companion reads no note. The note stays until the session begins again, as it does when the computer is turned off right after the end.

## Not in this change

- a session at a terminal, whose works stay held when the terminal is closed
- a session whose process is killed without its hooks
- the works that a session which was archived before this change holds
- the worktree and the branch that an archive leaves behind

## Capabilities

### Modified Capabilities

- `leaving-a-session`: an archive is a leaving, how it is told from a stop of the bridge, and the note.
- `asking-while-a-session-is-open`: a companion waits one look longer after such an end.
- `telling-whether-a-session-works`: the same for the companion that told the end of the process.

## Impact

- `crates/hivemind`: the hook at an end, the companion, and which process started another one.
- `README.md`: the section on leaving a session.
- A server: nothing. It gets the request that it knows.
