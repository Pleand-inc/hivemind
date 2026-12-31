# Send a check to an organization

## Why

A computer can take a check that a member of an organization sent, and nothing sends one. The server keeps the line and tells its form, and a person would have to write the requests by hand, with a bundle of the commits that the remote lacks.

## What Changes

- `hivemind check run --organization <organization> -- <command>` has another computer of the organization run the command on the code of this checkout, waits for its end, prints its output and ends with its exit status. It stands where the command alone would stand.
- The code is what the checkout holds at that moment, with what was not committed and with files that are new. No commit has to be made for it, and nothing in the checkout changes.
- Only the commits that the remote lacks are sent.
- When no other computer ran the command to its end, `hivemind` ends with 75, so that a script can run the command on this computer then.
- Ctrl-C ends the check on the other computer too.

## What it costs

- What git does not ignore leaves the computer: a new file with a secret in it, too, when no ignore file names it. It goes to the server, stands in the database of the organization until the check is over, and to the computer that runs the check. The command stays there with its output.
- Before each check the remote is asked which branches it has. That takes about a second.
- The sender believes what the other computer tells. A member can tell that tests passed which they did not run.
- The output comes when the command ended, and not while it runs. It holds what the command wrote to its standard output and to its standard error, as one text, and of a longer one the last 1,000,000 bytes.
- When the server cannot be reached at the moment of a Ctrl-C, the check goes on at the other computer until its time is over, and `hivemind` says so.
- A check waits for up to 2 minutes when each computer that could take it is at work.

## What speaks against it

- The program `git push` and a check of the hosted repository do the same for what was pushed. They need a commit and a branch at the remote for each try.

## Not in this change

- a command that decides by itself which of this computer and another one runs the command
- a check without a remote named `origin`
- a list of the checks that this computer sent
- a release

## Capabilities

### New Capabilities

- `sending-a-check`: how a check is made from a checkout, and how its end comes back.

## Impact

- `crates/hivemind`: the command line with `hivemind check run`, and new modules for the code that is sent, the check that was sent and the signals.
- `README.md`: the command, what leaves the computer, and the status 75.
