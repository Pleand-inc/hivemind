# Take over a work

## Why

A session holds a work and dies, or it goes on with something else, or its person cleared its conversation. The work stays held. Another session that is to go on with it runs `hivemind work claim` and is refused, and the holder that could give the work back is gone. The record then says for good that somebody works on it.

A session must not decide by itself that another one is dead. One that thinks for an hour and one whose computer is off look the same in the list. A person knows, and says so to a session.

## What Changes

A session takes over a work that another session holds, when a person asked for that in the conversation of this session, by the name of the work:

```sh
hivemind work claim move-the-button --said 'take over move-the-button'
```

- `--said` takes the words of the person as the person wrote them. A part of a message is enough, and white space can differ.
- `hivemind` looks for the words in what a person wrote in the conversation of this session, in the file that Claude Code keeps on the computer. It sends them only when it found them. What the session wrote, the result of a tool, a message of another session and a text of Claude Code do not count.
- The server decides. It takes the work from its holder when the words hold the name of the work, and keeps the words and the earlier holder.
- The command prints the work as `claim` does. When the words were not found, when they do not name the work, or when the conversation could not be read, it says so and nothing changes.
- A claim without `--said` stays as it is. When another session holds the work, its line now says how a person can have it taken over.
- In a session that `hivemind` started nobody writes until a person opens it at a terminal. The text with which it was started does not count, and neither does the text that was handed over on the web. A person who opens it can ask in it as in each other session.
- The spec `requests-to-the-server` holds the new field and the two new words of a refusal, so that a person who writes a server reads them there.

## What it costs

- `hivemind` reads a file whose form belongs to Claude Code and can change with each version. When the marks that it looks for are gone, it finds no words, and no work can be taken over until `hivemind` is changed too.
- The words that a session gives leave the computer. Nothing else of the conversation does.
- The session whose work was taken learns it only at its next command, which is refused. Until then two sessions can work on one thing.
- The words count for as long as the conversation is there. A session can give words again that a person wrote yesterday for something that is settled.
- The check shows that a person wrote the words, and not what the person meant by them. A question on the work holds its name too. The record keeps the words, so that a person can see it.
- The check is made against a session that is mistaken, and not against one that cheats. A program that starts Claude Code at a terminal with a text, and one that writes into the file of the conversation, are not told apart from a person.
- A session can take over the work of another person in the same organisation. The person of that work is not asked.

## What speaks against it

- A person can end the old session, or have it release the work. That does not help when it is gone, when it runs on another computer, or when its conversation was cleared.
- The server could free each work whose holder gave no sign for some time. A session that a person opened gives no sign but its commands, so a work would be taken from a session that is in the middle of it.

## Not in this change

- what the server does with a work that was handed over and whose session still lives
- telling a session at once that its work was taken
- having the session after `/clear` hold the works of the one before by itself
- other agents than Claude Code
- a release

## Capabilities

### Modified Capabilities

- `holding-work`: the option `--said` of `claim`, where and how the words are looked for, and what the command says when they are not found or the server does not take the work over.
- `requests-to-the-server`: the field `said` of `claim`, two words of a refusal, and what a server does with a work that is taken over.

## Impact

- `crates/hivemind`: the words of `claim`, a reader of the conversation of a session, the request of `claim`, and the lines of three refusals.
- `README.md`: the section on the record of works, with the option and with what a person writes for it.
