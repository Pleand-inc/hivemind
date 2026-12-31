# Design

## Context

"The guide" is the [Microsoft Azure REST API Guidelines](https://github.com/microsoft/api-guidelines/blob/vNext/azure/Guidelines.md). "The earlier requests" are those that the program sends at the commit in `base`, and "the new requests" those of this unit.

- A command of the record is one `POST` at `/works/<name>/<command>`. Its body has the session and, when it was named, the organization. The answer is 200 with the work, or 409 with `{"refused":"<word>"}`.
- A leaving, a following and a sign request are each a `POST` with a path of its own under `/sessions/<session>`, and a question and its end are each a `POST` under the work.
- The program sends a command once and keeps nothing of it. When the answer is not clear, the session gives the command again. So a server answers a command that comes twice as it did the first time.
- The program believes that a command was done only when the answer has the work as the command leaves it.

The levels are the API level, for the method, the path, the answer and the refusal, the architecture level, for a command that is done in part and for a server that knows other requests, and the content level, for the lines that a session reads.

| Question of the API level | Answer |
| --- | --- |
| Which thing does the request change? | A work, a part of it, its branches, a session among its holders, a session, or a question. No path has a word for an act |
| Which act is it? | `PUT` for a work, a holder and a question, whose names the computer gives. `PATCH` for what changes in one of them. `DELETE` for a holder. `POST` for a branch, which has no name of its own in a path |
| Does none of the methods express an act? | No act is left over |
| What does a second request with the same content do? | It has the effect of one, and gets the same answer. A second `PUT` of an open work is refused with `exists` |
| What changes together? | What one request holds. The two commands of two requests are decided below |
| How is a refusal told? | With 400, 404 or 409 and `{"error":{"code","message"}}` |

## Decisions

### Each command is a change of the thing that it speaks of

| Command | Earlier request | New request |
| --- | --- | --- |
| `start`, `open` | `POST /works/<name>/start`, `…/open` | `PUT /works/<name>` with the state `held`, `open` |
| `claim` | `POST /works/<name>/claim` | `PUT /works/<name>/holders/<session>` |
| `request` | `POST /works/<name>/request` | `PATCH /works/<name>` with the request, its parts or both |
| `tick`, `untick` | `POST /works/<name>/tick`, `…/untick` | `PATCH /works/<name>/parts/<number>` |
| `note` | `POST /works/<name>/note` | `PATCH /works/<name>` with the texts, `POST /works/<name>/branches` with the branch |
| `release` | `POST /works/<name>/release` | `DELETE /works/<name>/holders/<session>` |
| `complete` | `POST /works/<name>/complete` | `PATCH /works/<name>` with the state `done` |
| A leaving | `POST /sessions/<session>/leave` | `PATCH /sessions/<session>` with the state `left` |
| A following | `POST /sessions/<session>/follow` | `PATCH /sessions/<session>` with `earlier` |
| A sign request | `POST /sessions/<session>/sign` | `PATCH /sessions/<session>` with a state |
| A question | `POST /works/<identifier>/questions` | `PUT /works/<identifier>/questions/<question>` |
| The end of a question | `POST …/questions/<question>/end` | `PATCH …/questions/<question>` with the state `ended` |

Reason: the guide has the path name a thing and the method say what becomes of it. A holder is a thing of its own, because a session is put there and taken away, and nothing else of the work changes with it.

The words of the commands stay. A session types `claim` and `release`, and this unit changes nothing of that.

Cost: the server cannot tell the text of a `release` from that of a `note`, and it tells three requests at `/sessions/<session>` apart by the body. A server that knows sign requests and no leavings has to look for the state `left`, because it would otherwise take it for a word that it does not know and answer that all is well. The Purpose of `requests-to-the-server` says so.

### The session and the organization stand in the path or in the query

The session stands in the path where it is the thing that changes, and else in the query. The organization stands in the query, with nothing behind `organization=` for a work of no organization. No body has either of them.

Reason: the body of a `PATCH` is the change of the thing in the path, and neither the session nor the organization is what the request changes there. A `DELETE` and a `GET` have no body, so with the query each request says in one place who asks and for which organization.

The text of an organization is one that a person gave it, with spaces, `&` or letters of any script in it. Every byte but the unreserved ones of RFC 3986 is percent-encoded, a space as `%20`. Some readers of a query take a plus sign for a space and others do not. With `%20` and `%2B` both read the same text.

Cost:

- The id of a session and the name of an organization stand in the address of a request, which a server and what stands before it can write into their logs. `GET /works` had the session there before.
- A very long text of an organization can make an address that a server does not take. The program says then that it is not known whether the record was written.

### A release with what comes next is two requests, the text first

The program sends the `PATCH` with `next`, and the `DELETE` only after the answer that the text was written.

Reason: a `DELETE` has no body, and the holder alone can write the text. In the other order nobody would hold the work when the text comes, and the server would refuse it.

Each of the two requests can come twice on its own. So a command of which the second request was lost is given again and does the rest.

Cost: when the `DELETE` took effect and its answer was lost, the session no longer holds the work, and the text of the second try is refused with `not-held`. The command then ends with 1 and says that no session holds the work, as a second `release` did before this unit. Without `--next` the second try ends with 0.

### A note with a branch and texts is two requests, the branch first

Reason: `branch-taken` and `bad-branch` are the refusals of a note that a session meets while it holds the work, and both speak of the branch. With the branch first they leave nothing written, and the sentence "This command wrote nothing" stays true for them. When the first request has no clear answer, the program does not send the second and says what it says of each such command.

A note with a branch alone, or with texts alone, stays one request.

Cost: another session can take the work over between the two. The branch is then written and the texts are not.

### A command that was done in part says what it wrote

When the first request was done and the second was refused or has no clear answer, the program names what was written, says of the rest that it was not written or that it is not known, and that the command can be run again. It does not say that nothing was written.

| Command | Line when the second request was refused |
| --- | --- |
| `note` | `This command wrote the branch for the work move-the-button, and not the rest of the note. Another session holds the work, 0a1b2c3d. This session does not hold it. The command can be run again with the same words.` |
| `release` | ``This command wrote what comes next for the work move-the-button, and did not give the work back. The work was handed over to this session. `hivemind work complete <identifier>` or `hivemind work fail <identifier>` ends it. The command can be run again with the same words.`` |

| Command | Line when the answer to the second request is not clear |
| --- | --- |
| `note` | ``The server answered with the status 500. This command wrote the branch for the work move-the-button before that. It is not known whether the rest of the note was written, and this session is not to count on it. hivemind keeps nothing of `hivemind work note move-the-button` for later. The command can be run again with the same words, and `hivemind work list` shows who holds the work.`` |
| `release` | ``The server answered with the status 500. This command wrote what comes next for the work move-the-button before that. It is not known whether this session still holds the work, and it is not to count on it. hivemind keeps nothing of `hivemind work release move-the-button` for later. The command can be run again with the same words, and `hivemind work list` shows who holds the work.`` |

Reason: a session that reads "wrote nothing" goes on as if the record were as before, and another session reads the text or the branch there. The sentences on the reason of a refusal are those that a refusal of the first request gets.

### A release is done with the status 204, and the program prints that this session does not hold the work

```
This session does not hold the work move-the-button.
```

Earlier it printed `Held by no session:` and the entry of the work.

Reason: the guide answers a `DELETE` with 204 and no content. The server gives 204 also when another session holds the work, when nobody does and when it is done, because the session is no holder in each of them. So "held by no session" would be a guess, and there is no work to print an entry of.

When the command named a place, the line has it too: `… the work move-the-button of the organization Lifts & Sons.`, and `… the work move-the-button without an organization.` A session can hold a work of one name in two places, and the line would else read as if it held neither.

An answer with another status that is no refusal leaves it open, also 200 with a work.

Cost:

- A `release` of a work that the session does not hold ends with 0. With `--next` it is still refused, with `not-holder`, `not-held` or `done`, because the text comes first.
- The terminal is told that there is no work after each `release` that ended with 0, as before. So a `release` of a work that the session did not hold now tells it that too, while the session can hold another one. The spec `telling-a-terminal-the-work` accepts the same of a `release` of one of several works.

### A sign of which the state is not known says `unknown`

Reason: a `PATCH` without a value changes nothing, and a server refuses it with 400. A server takes a state that it does not know for no state. So `{"state":"unknown"}` says what `{}` said.

Cost: a server has one word more that it must not show as a state of the session.

### A refusal is 400, 404 or 409 with a code, and the code decides

The body is `{"error":{"code":"<word>","message":"<text>"}}`, with `holder`, `work` and `organizations` beside `code`. The words are those of before. The program goes by the word with each of the three statuses, prints its own sentence for each word that it knows, and the word for another one. It reads no message, so an answer without one is a refusal too.

An answer with one of the three statuses and another body leaves open what the record holds.

Reason: the guide gives each refusal a status of its kind, and its body this form. The word says more than the status, and the program has a sentence for each word already, with what the session can do. The message is a text from outside. It can say something else than the sentence beside it, and it would stand among lines that a session takes for those of `hivemind`.

The other body is what a server gives that has no such address, or something that stands before the server. A 404 from there says nothing of the work.

Cost: a session that meets a new word reads the word alone, until the program knows it.

### The earlier requests are not sent as a second try

The program sends the new requests alone. It asks no server which form it knows, and an answer that says nothing of the new addresses brings no earlier request.

Reason: this unit is there so that the earlier addresses can end. A program that knows both keeps them alive, and nobody can say when the last one is gone.

Cost: a program of this version does not write the record of a server that has not the new addresses. By a reading of the code and not by a run:

| What the program does at such a server | What is seen |
| --- | --- |
| Each command | It ends with 1 and says that it is not known whether the record was written |
| A leaving that is answered with 404 | Nothing. The spec `leaving-a-session` prints nothing after 404, and the works stay held |
| A leaving with another status, such as 405 | The line that it is not known whether the works were let go of |
| A following | The line at the start of the later session that the works were not passed on, or that it is not known |
| A sign | The line `signs` of `hivemind hook show` has the status |
| A question that is answered with 404 | The question ended for the computer, and stands at the terminal alone |

So a server has the new addresses first, and a version with this unit goes to the computers after that. A program of an earlier version goes on at the earlier addresses for as long as the server keeps them.

### The rules on a request hold for the new ones

The key, the proxy, the redirects, the certificate, the seconds and `Retry-After` are as before for each method. A command of two requests gives each its 10 seconds, so it can take 20 seconds until it ends.

Reason: a server gives each request up some seconds before those 10 are over, and undoes what it had begun. One span for both requests would leave the second one less than the server counts on.

A `POST` and a `PUT` have a body and the header `Content-Type: application/json`. A `PATCH` has a body and the header `Content-Type: application/merge-patch+json`, which the guide gives a JSON Merge Patch. A `DELETE` has neither.

## Where the requests depart from the guide

| The guide | The requests | Reason |
| --- | --- | --- |
| Each request has `api-version` | They have none | One program calls these addresses. What it needs of a server stands in the spec, and a server gets a new address before a program that calls it is installed |
| Headers that begin with `x-ms-` | They have none | The name is that of Microsoft, and the body has the code of a refusal |
| A `PUT` that creates and a `POST` answer with 201, and the `POST` with the address of the new thing | The program takes 200 with the work and nothing else | A `start` that comes again is answered as the first one was. With one status for both, the program does not have to tell a work that was made from one that the session held already |
| A `PUT` replaces the whole | A `PUT` with `held` leaves a work as it is that the session holds already | A session gives `start` again when it does not know whether the first one arrived. A replacement would take the parts and their marks from the work |
| A `DELETE` of what is not there gets 204, and no 404 | A `DELETE` at a work that does not exist is refused with `missing` | A session that mistypes a name would else read that it gave back a work which it still holds |

## Order

1. A server has the new addresses beside the earlier ones.
2. A version of `hivemind` with this unit is released and installed.
3. The server ends the earlier addresses when no installed program calls them.

This unit is the program of the second step.

## Scenario review

One run searched 46 requirements. It returned 285 clauses, 37 of them not shown or shown in part under their own requirement, and 1 behavior that every scenario passed.

Ended: 2026-12-31T03:29:56Z

Cut:

- What a `release` prints was split from "A command that did what it asks prints the work", because it has no work and no entry.
- The answer to a `release` was split from "The answer to a command gives the work as the record then holds it".
- The note and the release of two requests stand in two requirements, because their order has two reasons and two sets of refusals.
- How the text of an organization is written in a query was split from "A command says of which organization a work is".
- A scenario was written for each alternative of two requests, for the message of a refusal and for a word with the status of another one.
- "A session that nobody asked for", "Another command while parts are not done" and "A command that finds what it wrote before" were reworded under their names, because a `release` has no work in its answer.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Each byte of an organization that is not unreserved is encoded: `!'()*:;@,$` | | "Characters that some encoders leave as they are" |
| A note with a branch and `waits` or `next` alone is two requests | | "A branch beside another text" |
| The second request goes only after an answer that says that the first did what it asks: 200 with another work | | "The branch is not written", "The text is not written" |
| A question holds nothing else of the computer or of the session | | "A question with what it asks", "A question alone" |
| No end that says `allow` after one that said `null` | | "The first end was not taken" |
| `what`, `waits` and `next` of another form | | "A body of another form" |
| A field beside the word that the spec does not name | "The computer passes over a field that this spec does not name" | "A field beside the word that the spec does not name" |
| A `GET /works` after a following has what is left of its 5 seconds | | "What a following leaves of the 5 seconds" |
| Why the second request was refused, for the other words | | "Other reasons for the rest", "A work is not given back" |
| A command that was done in part does not say that it wrote nothing | | "A work is not given back", "The rest has no clear answer" |
| The first of two requests has no clear answer | | "The first of two requests without a clear answer" |
| `list` takes no option on an organization | | "The list takes neither option" |
| A `release` of a work that the session did not hold tells the terminal of no work | | "A work that the session did not hold" |
| The first of two requests is answered with 500, and the terminal is told nothing | | "A command of which one request did not do what it asks" |
| The end of a question while the watcher waits for the list of sessions | | "The watcher waits for the list of sessions" |
| Behavior: a `release` for a named organization prints a line that does not say which place it speaks of | "When the command named an organization, the line names it too" | "The place that the command named" |

Asked:

- none

Dropped, each because a scenario of another requirement shows it:

- The headers and the key of a `DELETE`: "The key".
- 204 does not say who holds the work: "A work that this session did not hold".
- Another question has another identifier: "The process is killed and replaced". `cut` is `true`: "The edge" of the input of a question.
- A question is sent again only while it is open: "The question was never taken".
- The form of a name, the numbers of a part and an empty `said`: the requirements "The name of a work has one form", "An identifier is no name" and "Words that cannot be read send nothing" of `holding-work`.
- A note with several texts and with a branch: "A note with every field".
- Only 200 counts, a longer word is no refusal, and no answer leaves it open: "Another status", "A body of another form" and "The branch is not written".
- A command is done when each of its requests is: "The server does both" of the note and of the release.
- The fields beside the word are read: "Each refusal" and "Refusals that speak of an organization".
- The key of a sign request: "A session begins and works".
- Each command takes the options on an organization: "Each command with each option".
- A `release` prints a line of its own: "A work that is given back".
- A call that ran counts for a question that the web denied: "A yes at the terminal and then a no on the web".
- The watcher says `allow` or `deny`: "An answer of the web".

Not searched: what the table Added holds.
