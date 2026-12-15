# Normalize a Name

Declare the intermediate value at the top of the function before assigning it.

```go
package names

import "strings"

// Normalize trims a name and converts it to lowercase.
func Normalize(name string) string {
	var (
		normalized string
	)

	normalized = strings.TrimSpace(name)

	return strings.ToLower(normalized)
}
```
