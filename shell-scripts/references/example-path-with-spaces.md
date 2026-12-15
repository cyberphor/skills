# Preserve file paths containing spaces

A local utility prints the size of each input file. The caller can provide file paths containing spaces. Forward the arguments as separate strings and redirect file input so a leading dash is handled as part of the filename.

```sh
#!/bin/sh

main() {
    for file do
        if [ ! -r "$file" ]; then
            printf 'Cannot read %s\n' "$file" >&2
            return 1
        fi
        wc -c < "$file" || return 1
    done
}

main "$@"
```

Run `sh -n` and ShellCheck when available. Use an isolated fixture named `two words.txt` and confirm a second, missing file produces a diagnostic and an unsuccessful exit.
