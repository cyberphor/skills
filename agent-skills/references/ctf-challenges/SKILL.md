---
name: ctf-challenges
description: Creates, reviews, and updates Capture The Flag (CTF) challenges. Use when asked to create, review, or update a CTF challenge.
compatibility: Requires cargo, make, and rustc to install ctffactory from source.
metadata:
  author: Victor Fernandez III
---

## Prerequisites

Check if the tools listed below are installed. If any of them are not installed, stop what you are doing, report which tools are missing, and do not continue.

* `cargo`
* `make`
* `rustc`

## Creating CTF Challenges

1. Check if `ctffactory` is installed. If it is not, run `make` in the skill's [scripts/ctffactory](./scripts/ctffactory/Makefile) directory.
2. Check existing challenges for the same task and conditions.
3. Use `ctffactory` to create a Markdown file with the task, conditions, and standard.

## Reviewing CTF Challenges

1. Verify that participants can solve the task using the supplied inputs under the stated conditions.
2. Check that the standard distinguishes a correct submission from an incorrect one.
3. Keep only Task, Conditions, and Standard in the participant file. Exclude solutions, answer keys, and organizer notes.

## Updating CTF Challenges

1. Edit the affected sections in the existing Markdown file.
2. Verify that the revised conditions still allow participants to meet the standard.

