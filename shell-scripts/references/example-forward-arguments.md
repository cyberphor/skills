# Forward Search Arguments

Use `grep -F -e` to mark the literal search text, then forward file operands with `"$@"`. Quoting preserves each argument, including spaces and empty strings.

```sh
#!/bin/sh

if [ "$#" -lt 2 ]; then
    printf 'Usage: %s TEXT FILE...\n' "$0" >&2
    exit 2
fi

search_text=$1
shift

grep -n -F -e "$search_text" -- "$@"
```

Use `--` to end option parsing before the file operands. Refer to a file named `-` as `./-` to pass it as a path.
