# Spell organization with z

## Why

A server and `hivemind` name an organization to each other: in a field, in a list and in two refusals. Both sides have to write the word with the same letters, and "organization" is the spelling that both are to have. `hivemind` writes "organisation" in each of these places, in two options, in what it prints and in its specs. No released version knows organisations, so the spelling can change now without a program or a server that has to know both.

## What Changes

- The options are `--organization <organization>` and `--without-organization`.
- The field of a work and of a command is `organization`, and the list beside a refusal is `organizations`.
- The refusals are `unknown-organization` and `ambiguous-organization`.
- The lines that are printed, the names in the code and in the tests, the specs and `README.md` take the same spelling.

Nothing but the spelling changes. The old words are taken nowhere.

## Not in this change

- the filed units, which are records
- another word of a server, of an option or of a line
- a release

## Capabilities

### Modified Capabilities

- `holding-work`: the two options, the lines and the refusals have the new spelling, and one requirement a new name.
- `requests-to-the-server`: the fields and the refusals have the new spelling, and one requirement a new name.
- `telling-a-session-its-works`: the reminder has the new spelling.

## Impact

- `crates/hivemind`: names, options, fields and texts. The test module `organisations` is called `organizations`.
- `README.md`: the two options and the word.
- A server: it has to say the words as the spec `requests-to-the-server` then gives them.
