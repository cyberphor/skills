# Keep both command failures visible

A script sorts and filters a local list of status lines. A pipeline would hide the sorting command's status in a POSIX shell. Save the intermediate data in a private directory and check both commands.

```sh
#!/bin/sh

main() {
    if [ "$#" -ne 1 ]; then
        printf 'Expected one input file\n' >&2
        return 2
    fi
    scratch_dir=$(mktemp -d "${TMPDIR:-/tmp}/status.XXX") || return 1
    trap 'rm -rf "$scratch_dir"' 0
    trap 'exit 1' HUP INT TERM

    sort < "$1" > "$scratch_dir/sorted" || return 1
    awk '/^READY /' "$scratch_dir/sorted"
}

main "$@"
```

Use a fixture with two unsorted `READY` lines and one other state. Confirm the ready entries print in order. A missing input path should fail before filtering.
