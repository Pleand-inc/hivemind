# Design

## Context

The word for an organization stands in the requests and answers between `hivemind` and a server, in two options, in the lines that `hivemind` prints, in the names of its code and tests, in three specs and in `README.md`. "The old spelling" is the one with s, and "the new spelling" the one with z.

The level is the architecture level, for what a program and a server of different spellings are to each other.

## Decisions

### The new spelling stands everywhere but in the filed units

The specs, the code, the tests, the printed lines and `README.md` change together, so that the word that a session reads is the one that it types and the one that a server gets. The filed units stay as they are, because they are records of what was built then. Why the word is spelled with z and not with s was not recorded.

### The old words are not kept beside the new ones

The one released version is 0.1.0, and its program has neither the options nor the fields. So nobody has a released program that knows the old words, and nothing is gained by taking both.

An old option gets the answer of each option that a command does not take. `hivemind work start move-the-button --what x --organisation Acme` sends nothing, ends with 2, and its standard error is

```
error: unexpected argument found

Usage: hivemind work start <name> --what <text> [--request <text> [--part <text>]...] [--organization <organization> | --without-organization]

For more information, try '--help'.
```

The usage gives the new option. `--without-organisation` gets the same answer, and so does `--color`. The requirement "Words that cannot be read send nothing" holds this, and its scenario "Each option at each fault" shows it with `--color`.

### A server that says the old words is not served

By a reading of the code, without a run:

| What such a server sends | What `hivemind` does |
| --- | --- |
| A work with the field in the old spelling | It passes over the field, as over each one that the spec does not name, and prints no line on the organization |
| The same as the answer to a command with `--organization` | It says that it is not known whether the record was written, because the organization of the request is not in the answer |
| The same as the answer to a command with `--without-organization` | It counts the command as done, also when the server put the work into an organization |
| A refusal in the old spelling | It says that the server refused the command, with that word |

So a server takes the new spelling before a program with this unit asks it. A server that keeps no works by organization is not touched.

## Scenario review

The three deltas hold the 19 requirements in which the word stands, whole, and the Purpose of `requests-to-the-server`. Two requirements and the scenarios with the word in their name are renamed. No sentence is new.

The review was one reading of the change, for anything other than the spelling. Each delta was compared with its main spec, and the code, the tests and `README.md` with the commit in `base`, each time after the old spelling in the older text was made the new one. What differed was the headings of the sections of a delta and the two pairs of a rename. No run searched the scenarios for a clause that none of them shows, because each clause is one of the main specs.

Ended: 2026-12-30T05:39:51Z
