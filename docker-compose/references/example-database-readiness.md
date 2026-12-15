# Wait for database readiness

A local API intermittently fails to start because PostgreSQL starts before it finishes initialization. Add a readiness test to the existing database service and wait for that test from the API.

```yaml
services:
  db:
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U $${POSTGRES_USER:-postgres}"]
      interval: 5s
      timeout: 3s
      retries: 12
  api:
    depends_on:
      db:
        condition: service_healthy
```

Merge the excerpt into the existing service definitions. Compose passes the escaped dollar sign through to the shell in the database container. Validate the effective configuration, then watch a cold start of the local stack. Check the database health and the API's first successful database request. Keep the application's reconnect behavior for later outages.
