# Clean Up a Temporary File

Sort a file into temporary storage and print the result after the sort succeeds. Supply an existing, trusted directory for temporary storage.

```sh
#!/bin/sh

if [ "$#" -ne 2 ] || [ -z "$2" ]; then
    printf 'Usage: %s FILE WORK_DIRECTORY\n' "${0##*/}" >&2
    exit 2
fi

case $2 in
    /*) scratch_directory=$2/sort.$$ ;;
    *)  scratch_directory=./$2/sort.$$ ;;
esac

umask 077
mkdir "$scratch_directory" || exit 1
temporary_file=$scratch_directory/sorted

cleanup() {
    rm -f "$temporary_file"
    rmdir "$scratch_directory"
}

trap cleanup EXIT

sort <"$1" >"$temporary_file" || exit "$?"

cat <"$temporary_file"
```

If the scratch directory already exists, `mkdir` fails before the script writes any files. After successful creation, the `EXIT` trap cleans up on normal shell exit, including when `sort` fails.
