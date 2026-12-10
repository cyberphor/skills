---
name: zensical
description: Creates and updates Zensical documentation with a Finch-style User Guide and Developer Guide. Use when asked to build or organize a project's Zensical docs.
compatibility: Requires access to the target project and Zensical for local builds and previews.
metadata:
  author: Victor Fernandez III
---

# How to Write Zensical Docs

## Set Up the Layout

1. Find the project's Zensical configuration and content directory. For an existing site, preserve its paths, settings, and published links.
2. For a new site, copy the contents of `assets/template-docs/` to `docs/src/`. Keep `zensical.toml` next to `content/`. Set `site_name` to the project name and replace the starter content with verified project details. [Starter configuration](assets/template-docs/zensical.toml).
3. Set explicit navigation under `[project]`. Put Home first, followed by User Guide and Developer Guide. Put each guide's `index.md` first in its group and enable `navigation.indexes` so the group opens its landing page. Use paths relative to `docs_dir`. [Finch configuration](https://github.com/deathlabs/finch/blob/main/docs/src/zensical.toml) · [Zensical navigation](https://zensical.org/docs/setup/navigation/).

## Write the Guides

* **Home** gives a short project overview and links to both guides.
* **User Guide** starts with installation and first use. Add a page for each common user task.
* **Developer Guide** starts with contributor setup and the build and test workflow. Add architecture, interfaces, and contribution pages as needed.

Link readers from each guide's landing page to its first task. Use the repository's actual commands and requirements. Link to related pages with relative Markdown paths. When shared terms need definitions, add `GLOSSARY.md` after the two guides in the navigation.

## Check the Site

Run the project's docs build command or `zensical build --strict` from the configuration directory. Preview with `zensical serve`. Open Home, both guide landing pages, and their Getting Started pages. Check navigation, relative links, and code blocks. [Zensical build command](https://zensical.org/docs/usage/build/).

## Examples

* For a CLI, put installation and the first command in User Guide Getting Started. Put the source build and tests in Developer Guide Getting Started.
* For a library, put the first import and API call in the User Guide. Put compatibility decisions and release procedures in the Developer Guide.
* When adding a troubleshooting page, link it from the relevant guide index and place it in that guide's navigation.
