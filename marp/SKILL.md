---
name: marp
description: Creates, reviews, and updates Markdown slide decks with Marp CLI. Use when asked to create, review, or update Marp slides or their HTML, PDF, PowerPoint, or image exports.
compatibility: Requires Marp CLI. PDF, PowerPoint, and image exports also require Chrome, Chromium, Edge, or Firefox.
metadata:
  author: Victor Fernandez III
---

## Prerequisites

* Check the project for a Marp build command, configuration file, and custom themes
* Run `marp --version` with the project's Marp installation
* For PDF, PowerPoint, or image exports, locate a supported browser
* If Marp cannot find the browser, specify its executable with `--browser-path`
* If a required tool is missing, stop the affected conversion and report the missing tool

## Create

1. Identify the audience, main point, and requested output format.
2. For a new deck, copy [the starter deck](assets/template-deck.md) to the project as `deck.md`.
3. For an existing document, preserve the original and adapt a copy for slides.
4. Set the theme and pagination in the YAML front matter.
5. Give each slide one main point and a descriptive heading.
6. Separate slides with a line containing only `---`. Leave a blank line on each side.
7. Put speaker notes in HTML comments on the corresponding slide.
8. Use an underscore for [directives](https://marpit.marp.app/directives) that apply to one slide, such as `<!-- _paginate: false -->`.
9. Run the project build command or select the matching [Marp CLI](https://github.com/marp-team/marp-cli) command below.

### Export a deck

```sh
marp deck.md --output deck.html
marp deck.md --pdf --output deck.pdf
marp deck.md --pptx --output deck.pptx
marp deck.md --images png --output slide.png
```

* To export only the first slide, replace `--images png` with `--image png`
* For editable PowerPoint slides, check support for the experimental `--pptx-editable` option. Standard PPTX exports use slide images
* For HTML, keep linked assets accessible relative to the exported file
* For other formats, use `--allow-local-files` only after verifying that the deck and its local resources are trusted

## Review

1. Read the conversion warnings and confirm that the requested files exist.
2. Compare the slide count and order with the Markdown source.
3. Inspect each rendered slide for clipped text, missing images, and unreadable code.
4. Check that the theme and pagination apply to the intended slides.
5. Verify that the exported deck includes only the speaker notes intended for recipients.

## Update

1. Edit the Markdown source or theme and preserve unrelated content.
2. For a live preview, run the following command and stop it after review.

```sh
marp deck.md --watch --preview
```

3. Regenerate each requested format with the original build options.
4. Repeat the review for each export.
