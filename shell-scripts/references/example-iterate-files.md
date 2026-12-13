# Iterate Over Matching Files

Use POSIX `find -exec ... {} +` to pass matched paths as arguments. The shell loop receives each path intact, including filenames with whitespace or newlines.

```sh
#!/bin/sh

root=${1:-.}
case $root in
    /*) ;;
    *)  root=./$root ;;
esac

find "$root" -type f -name '*.log' -exec sh -c '
    for file do
        printf "%s\000" "$file" || exit 1
    done
' sh {} +
```

The `./` prefix lets a relative path start with `-`. The first `sh` operand after the command string becomes `$0`, leaving matched paths in `"$@"`. The output uses a NUL byte after each path so a consumer can distinguish a newline in a filename from a separator.
