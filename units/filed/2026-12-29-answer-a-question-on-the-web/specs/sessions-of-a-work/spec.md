# Spec Delta

## Purpose

States how `hivemind` starts the agent for a work, how it finds the session that the agent started, what the agent is told and what it is not given, and how its session reads what the work asks with `hivemind work show`.

The agent is the program with its first arguments that the settings name as `agent`, which is `claude --bg` unless they name another. It is a program that starts a session, prints the id of that session, lets it go on by itself, and ends. The text of the start is the one argument that `hivemind` adds, but for the hooks that the spec `questions-of-a-session` gives to Claude Code. The list of sessions is what the program prints that the settings name as `sessions`, which is `claude agents --json` unless they name another. The work, its identifier and what it asks are those of the spec `requests-to-the-server`, a run and a record those of `taking-work`, and the settings and the key those of `settings-of-a-computer`.

In the scenarios the agent is a program of the test that writes down what it gets, prints the id `7c5dcf5d` and leaves a session behind whose process goes on, the list of sessions gives that id with the number of that process, the folder for sessions is `/srv/projects`, the key is `k-3f9a`, and W is the work `0b7c1f0e-5d0a-4c39-9a55-2f6f1c0a7e11`, which asks `Move the button to the left`, unless a scenario says otherwise.

## MODIFIED Requirements

### Requirement: The agent is started with the text of the start as its last argument

A run starts the program of `agent` with the other words of `agent` as its arguments and the text of the start as one last argument, without a shell. For Claude Code the two arguments of the spec `questions-of-a-session` stand before these words. The program runs in the folder for sessions, and its standard input is empty.

#### Scenario: An agent with arguments

- **WHEN** `agent` is `["/opt/agent", "--in", "a $HOME b"]`, and a run starts the agent for W
- **THEN** `/opt/agent` gets the arguments `--in`, `a $HOME b` and the text of the start, its working folder is `/srv/projects`, and its standard input ends at once

#### Scenario: An agent that is found by its name

- **WHEN** `agent` is `["agent"]`, and a folder of `PATH` holds a program `agent`
- **THEN** that program is started

#### Scenario: Claude Code

- **WHEN** `agent` is `["claude", "--bg", "a $HOME b"]`, and a run starts the agent for W
- **THEN** `claude` gets five arguments, of which the last three are `--bg`, `a $HOME b` and the text of the start, its working folder is `/srv/projects`, and its standard input ends at once
