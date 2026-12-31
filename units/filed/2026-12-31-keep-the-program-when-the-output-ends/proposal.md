# Keep the program when the output ends

## Why

On macOS the install script of `0.5.0` deletes the program that it just put in use when it can no longer write its output, as in `hivemind update | head -1` started by a program that ignores the signal of a broken pipe. `~/.local/bin/hivemind` is then a link to nothing, and the hook of Claude Code fails at each start of a session until hivemind is installed again.

## What Changes

- **A version that came into use stays**, whatever ends the script after that.

## What it costs

- The script still ends with a status other than 0 when it cannot write its output, although the new version is in use.

## Not in this change

- the `install.sh` of `0.5.0`. A release that is published is not changed, so an installation of `0.5.0` keeps the fault.

## Capabilities

### Modified Capabilities

- `installing-the-program`: what stays when the script ends after the new version came into use.

## Impact

- `release/install.sh`, which `hivemind update` runs too.
