# Tell the steps that a watcher passed over

## Why

A step that the server did not take waits on the computer. The watcher of its session tells it again before the next heartbeat, so the web learns within 75 seconds that a pull request is open or that a work ended.

Two sessions on one computer can break that. Their watchers take turns, and one that finds another at work tells nothing, sends its heartbeat, and comes back a minute later. It does so also when the other one had nothing to tell and only looked. The step is then told a minute late, and later still when the two meet again.

- In a trial in which two watchers were due at one moment in each of 400 minutes, and a step of the second waited each time, 192 steps came after their heartbeat, between 60 and 360 seconds after it.
- The same happens beside a command of another work, and beside a run that ends at a step of another work. Neither tells the step that the watcher passed over, and nobody does before the next heartbeat.
- The test `a_run_a_command_and_the_watcher`, which gives such a step 75 seconds and has two watchers, failed at a [first attempt of the checks](https://github.com/Pleand-inc/hivemind/actions/runs/52550448234/job/162591272949) and passed at a later one. Its log does not show when the two watchers met.

## What Changes

- A watcher none of whose steps waits sends its heartbeat and holds back nobody. So a step that waits is told before its heartbeat, also when the heartbeats of several sessions are due at one moment.
- A watcher that has a step to tell and finds another process of `hivemind` at work sends its heartbeat on time, as today. It then tries again every second, and tells the step as soon as the other one is done, and no longer a minute later.

Nothing changes for a session, for a person or in the requests that a server gets. The order of the steps of a work stays, and a heartbeat is due every 60 seconds as before.

## What it costs

- A server can get the heartbeat of a work before a step that waited. It could before, and then the step came a minute later.
- When a run told the step meanwhile and the server refused it, the watcher tells it once more right after the run, so the server gets that step once more in that minute.
- When the other one is done shortly before the next heartbeat, and the server gives no answer, the watcher tells the step twice before that heartbeat, which then comes up to 10 seconds later than beside a step that waits today.
- While a watcher tells what it passed over, the end of a question of its session waits, as it does during each heartbeat.

## What speaks against it

- The step is never lost, and it comes at the latest when the watchers no longer meet. Two watchers seldom come to one moment by themselves. A command or a run that is at work for seconds is met more often.
- The test alone could get more time. The specs promise the 75 seconds, so the test is right.

## Not in this change

- a run that goes on to the steps of the other works after one that the server did not take
- how long a run and a command wait for each other
- heartbeats that are spread over the minute
- a release

## Capabilities

### Modified Capabilities

- `watching-a-session`: when a watcher counts as at work, and when it tells a step that it passed over.
- `requests-to-the-server`: when a step that the server did not take comes again while `hivemind` is at work for another work.

## Impact

- `crates/hivemind`: what the watcher does at a heartbeat and between two looks.
- `models`: a new model, `passing.qnt`, and one act more in `watching.qnt`. `.github/workflows/checks.yml` runs the new one.
- A server: nothing. A watcher of the version before goes on as it is for as long as its session lives.
