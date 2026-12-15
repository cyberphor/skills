# Clean up private temporary files

A script runs a local reporting command that generates a temporary file. Create a private directory first and clean it up on script exit.

```sh
#!/bin/sh

main() {
    scratch_dir=$(mktemp -d "${TMPDIR:-/tmp}/report.XXX") || return 1
    trap 'rm -rf "$scratch_dir"' 0
    trap 'exit 1' HUP INT TERM

    printf 'summary\n' > "$scratch_dir/report.txt" || return 1
    cat "$scratch_dir/report.txt"
}

main "$@"
```

Check that success prints the report and leaves no scratch directory. Use a fixture with an unusable temporary path to confirm the script reports the failed setup and stops.
