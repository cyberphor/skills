# Backfill rows before requiring a field

A notes app needs to require a `visibility` field. Existing rows lack a value. First add the field in a nullable schema migration. In a subsequent data migration, assign the application-approved default to existing rows with the historical model.

```python
def backfill_visibility(apps, schema_editor):
    Note = apps.get_model("notes", "Note")
    Note.objects.using(schema_editor.connection.alias).filter(
        visibility__isnull=True,
    ).update(visibility="private")
```

Wire the function into `RunPython` after the nullable field exists. Decide and document the reverse policy before finalizing the migration. Make the field required in the next schema operation. Check existing rows and the new constraint against an isolated database.
