# Name a Boolean helper for its condition

A path filter needs to skip dotfiles. Name the Boolean helper for the condition it checks. Use a descriptive binding for the derived name.

```rust
use std::path::Path;

pub fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|file_name| file_name.to_str())
        .is_some_and(|file_name| file_name.starts_with('.'))
}
```

The helper uses a leading dot as the project's definition of hidden for UTF-8 filenames. Check `.settings`, `notes.txt`, and a path without a filename. Run formatting and Clippy.
