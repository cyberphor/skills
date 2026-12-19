---
name: journal-articles
description: Creates, reviews, and updates journal articles. Use when asked to create, review, or update a journal article.
metadata:
  author: Victor Fernandez III
---

## Creating Journal Articles

Create one folder per article in the user's project. Use a short, hyphenated title for the folder name.
Copy the journal's LaTeX template and [Markdown starter](assets/template-article.md) into that folder. Name the Markdown copy `article.md`. Reuse existing files without overwriting the author's work.

```text
cyber-defense-readiness/
├── article.md
└── template-cdrarticle.tex
```

Draft and revise all content in `article.md`. Keep the LaTeX template unchanged.
When the user requests LaTeX or a PDF, apply the template to the Markdown content in a separate `article.tex`.

1. Identify the journal, article type, intended readers, and publication stage.
2. Check the journal's author instructions and the supplied template for formatting and length requirements.
3. State the question or central argument and explain what the article contributes to existing work.
4. Map each claim to the author's evidence or a verified source. Flag missing evidence, results, and author details.
5. Organize the manuscript around the argument. For empirical work, describe the methods, findings, limitations, and implications.
6. Write the abstract after the body. Check that the title, abstract, and conclusion reflect the same findings.

### Creating Articles for the Cyber Defense Review Journal

Use [template-cdrarticle.tex](assets/template-cdrarticle.tex), version 2.1, for CDR articles.
Follow the content guidance while drafting in Markdown. Apply LaTeX commands only in `article.tex` during export.

1. Select exactly one active `\documentclass` and one `\cdrArticleType`. Keep `\documentclass` first and preserve `\input{config}`.
2. Replace the template's final print setting with the appropriate review example below for a new submission.
3. Replace the sample front matter. Aim for a two-line title with a maximum of three lines.
4. Write a self-contained abstract of 150–200 words. Omit citations, figures, tables, and equations.
5. Supply 5–7 comma-separated keywords in `\keywords`. Preserve `\maketitle\newpage`.
6. Replace the instructions, sample content, and example appendix with the manuscript. Adapt the recommended headings to the argument.
7. Use American English and define acronyms at first use.
8. Keep Chicago author-date citations with `biblatex-chicago` and Biber. Point `\addbibresource` to the manuscript's verified bibliography.
9. Reserve footnotes for explanatory comments. Keep `\printbibliography[title=REFERENCES]`.
10. Place labeled figures and tables near their first mention. Provide alt text and check grayscale readability and 300 dpi minimum resolution.

#### Research Article example

Use double-blind review. The typical length is 3,000–12,000 words excluding the abstract and references.

```latex
\documentclass[cdrreview,anonymous,review]{cdrart}
\cdrArticleType{Research Article}
```

* State the research questions and contribution in the introduction
* Relate the study to academic literature and explain the research design
* Present the findings, limitations, and implications for cyber defense
* Check the review files for identifying details in headers, metadata, acknowledgments, biographies, and discussion of prior work

#### Professional Commentary example

Use single-blind review. The typical length is 2,500–6,000 words excluding the abstract and references.

```latex
\documentclass[cdrreview,review]{cdrart}
\cdrArticleType{Professional Commentary}
```

* Include the author's name and affiliation
* Introduce the operational or policy problem and explain the author's perspective
* Support original recommendations with relevant sources and the author's documented experience

#### CDR publication and submission checks

* Use Senior Leader Perspective only by invitation. Follow editorial instructions for that type and Editorial
* Use the template's in-press option for an in-press draft and `cdrprint` alone for final print after acceptance
* Keep each author biography within 150 words in the `biography` environment
* Record substantive AI-generated text, code, tables, or figures in `acks` with the tool and affected sections
* Preserve disclosures separately when review mode hides acknowledgments. Language polishing alone needs no disclosure under this template
* Check author approval and permissions for third-party material

Before compiling, check for LaTeX, Biber, `biblatex-chicago`, the journal's `cdrart.cls` and `config.tex`, the bibliography, and referenced assets.
If any are missing, stop the build and report the missing items. Continue preparing the source.
For a LaTeX submission, provide the source files and compiled PDF after checking citations, cross-references, and review anonymity.

## Reviewing Journal Articles

* Check the manuscript against the selected journal's instructions and review stage
* Verify quotations, page numbers, and cited claims against the original sources
* Identify unsupported conclusions and discrepancies between the abstract, results, tables, and figures
* Report each issue with its location, impact, and proposed correction

## Updating Journal Articles

1. Match requested revisions to manuscript sections and reviewer comments.
2. Revise the existing `article.md` in place. Preserve the author's meaning and distinguish proposed changes from verified findings.
3. Update affected summaries, figures, citations, and cross-references.
4. Refresh requested exports from Markdown. Repeat the review checks and report unresolved questions.
