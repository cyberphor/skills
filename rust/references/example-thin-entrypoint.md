# Keep the binary entry point thin

A package named `line_summary` counts nonempty lines. Put that behavior in an importable function in `src/lib.rs`.

```rust
pub fn count_nonempty_lines(input: &str) -> usize {
    input.lines().filter(|line| !line.trim().is_empty()).count()
}
```

In `src/main.rs`, read input and call the library function.

```rust
use std::io::{self, Read};

fn main() -> io::Result<()> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    println!("{}", line_summary::count_nonempty_lines(&input));
    Ok(())
}
```

Run formatting and Clippy. Pipe a blank line and two nonempty lines into the executable and check for output `2`.
