# Count Checkout Errors

Count checkout lines containing `error` over the trailing five minutes.

```logql
sum(count_over_time({service="checkout"} |= "error" [5m]))
```

[Metric queries](https://grafana.com/docs/loki/latest/query/metric_queries/).
