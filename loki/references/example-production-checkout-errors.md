# Find Production Checkout Errors

Find production checkout lines that contain `error`.

```logql
{service="checkout", environment="prod"} |= "error"
```
