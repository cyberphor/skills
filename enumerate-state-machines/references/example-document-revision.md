# Document Revision

A document revision starts as a draft with a title.

```mermaid
stateDiagram-v2
    [*] --> Draft
    Draft --> Draft: Edit
    Draft --> Published: Publish
    Published --> Archived: Archive
```

## States

| State     | Meaning                                            |
| --------- | -------------------------------------------------- |
| Draft     | An editor can change the revision.                 |
| Published | Readers can access the revision.                   |
| Archived  | The revision is available in the document history. |

## Transitions

| Current State | Event   | Preconditions                        | Next State | Effects                                    |
| ------------- | ------- | ------------------------------------ | ---------- | ------------------------------------------ |
| Draft         | Edit    | An editor supplies a revised body.   | Draft      | Save the revised body.                     |
| Draft         | Publish | The draft has a nonempty body.       | Published  | Make the revision available to readers.    |
| Published     | Archive | A newer revision has been published. | Archived   | Move the revision to the document history. |

## Invariants

* The revision retains its identity throughout its lifecycle.
* The revision's content stays fixed after publication.
