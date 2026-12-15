# Find Checkout Server Errors

Find JSON error entries with HTTP status 500 or higher.

```logql
{service="checkout"} | json | level="error" | status >= 500 | __error__=""
```
