# Preserve the quit key in a focused field

A terminal form has an editable title field and a global `q` shortcut. When the field has focus, forward the key message to the field and return its command. With focus outside the field, let the global shortcut return `tea.Quit`.

Simulate `q` while the field is focused and verify the title changes. Move focus away, send the same key, and verify the quit behavior. Use the key-message type for the project's installed Bubble Tea major version.
