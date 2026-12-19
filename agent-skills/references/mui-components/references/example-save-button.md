# Create a save button

The editor owns the save operation. Pass its callback and pending state to the button so the editor can prevent repeated submissions.

```tsx
import Button from '@mui/material/Button';

type SaveButtonProps = {
  saving: boolean;
  onSave: () => void;
};

export function SaveButton({ saving, onSave }: SaveButtonProps) {
  return (
    <Button type="button" variant="contained" disabled={saving} onClick={onSave}>
      {saving ? 'Saving…' : 'Save changes'}
    </Button>
  );
}
```

Focus the button and press Enter. Verify that the editor receives one request and disables the button until the request finishes.
