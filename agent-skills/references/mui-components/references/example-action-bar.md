# Update a responsive action bar

The editor’s buttons overlap on narrow screens. Change the layout of this action bar while keeping the existing submit and cancel behavior.

```tsx
import Button from '@mui/material/Button';
import Stack from '@mui/material/Stack';

export function EditorActions({ onCancel }: { onCancel: () => void }) {
  return (
    <Stack direction={{ xs: 'column', sm: 'row' }} spacing={2}>
      <Button type="button" onClick={onCancel}>Cancel</Button>
      <Button type="submit" variant="contained">Save changes</Button>
    </Stack>
  );
}
```

Render the action bar inside the editor form. Check both sides of the theme’s `sm` breakpoint. Verify that Tab reaches Cancel before Save changes and only Save changes submits the form.
