---
name: mermaid-diagrams
description: Writes, updates, and reviews diagrams in Mermaid syntax. Use when asked to create a Mermaid diagram, represent a workflow in Mermaid, or fix Mermaid rendering.
compatibility: A Mermaid-enabled Markdown preview or Mermaid CLI can render and check the output.
metadata:
  author: Victor Fernandez III
---

# How to Write Mermaid Diagrams

## Choose the Diagram Type

* Use `flowchart` for steps and decisions in a process.
* Use `sequenceDiagram` for messages between participants in time order.
* Use `stateDiagram-v2` for states and the events that change them.
* Use `erDiagram` for data entities and relationship cardinality.

Check the syntax for the chosen type and the features supported by the destination renderer. [Mermaid syntax reference](https://mermaid.js.org/intro/syntax-reference.html).

## Write and Check the Diagram

1. Identify the question the diagram answers. Check the source material for the steps, actors, or relationships it needs to show.
2. Use short labels and stable identifiers. Label branches, messages, or transitions so readers can follow the path. In flowcharts, quote node labels that contain punctuation.
3. Add `accTitle` and `accDescr` where the renderer supports them. Describe what the reader should learn from the diagram. [Mermaid accessibility options](https://mermaid.js.org/config/accessibility.html).
4. Use a fenced `mermaid` block in Markdown. Use raw Mermaid syntax in a standalone `.mmd` file.
5. Render in the target preview when available. Check the arrow direction, labels, and legibility. For a local SVG preview, run `mmdc -i diagram.mmd -o diagram.svg`. [Mermaid CLI](https://github.com/mermaid-js/mermaid-cli).

## Examples

* [Flowchart with a decision](references/example-flowchart.md)
* [Sequence diagram with an alternative](references/example-sequence-diagram.md)
* [State diagram with event labels](references/example-state-diagram.md)
