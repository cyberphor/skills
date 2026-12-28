---
name: makefiles
description: Creates, reviews, and updates Makefiles. Use when creating, reviewing, and updating Makefiles.
metadata:
  author: Victor Fernandez III
---

## Creating Makefiles

### Comments

* Delimit sections and targets using a banner-style comment that defines what the section or target will do when executed (below is an example)

```
# ---------------------------------------------------------
# Set default values
# ---------------------------------------------------------

.DEFAULT_GOAL := build
ENV_FILE ?= .env
include $(ENV_FILE)
```

### PHONY and SILENT

* Declare all non-file targets as `.PHONY` and `.SILENT` so `make` always runs them and suppresses command echoing (below is an example)

```
# ---------------------------------------------------------
# Build the container image
# ---------------------------------------------------------

.PHONY: build
.SILENT: build

build: 
  docker build -t deathlabs/demo:0.1.0 .

```

### Messages

* Use `echo` messages sparingly
* When including `echo` messages, use the following prefixes:
  * `[*]`: use when something is starting
	* `[x]`: use when something goes wrong
	* `[+]`: use when something completed or happened successfully 
	* `[!]`: use when for all other situations 

### Syntax

* Use POSIX-compliant syntax to promote portability
* Write syntax so it's easy to read even if its redundant (clear is better than clever)

## Reviewing Makefiles

* If the Makefile does not follow the guidance in the [Creating Makefiles](#creating-makefiles) section, flag what is wrong and propose the changes required to make it acceptable
