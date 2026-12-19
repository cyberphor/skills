# Review a project name field

The field uses a placeholder as its only label. After the user types, the hint disappears. A red border gives no explanation when validation fails.

Keep the label visible and explain how to correct the error.

```tsx
import TextField from '@mui/material/TextField';

export function ProjectName({ error }: { error?: string }) {
  return (
    <TextField
      id="project-name"
      name="projectName"
      label="Project name"
      error={Boolean(error)}
      helperText={error || 'Choose a name for this project.'}
    />
  );
}
```

Pass `error="Enter a project name."` after an empty submission. Check that the input’s accessible description includes the error message.
