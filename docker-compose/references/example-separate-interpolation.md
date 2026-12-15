# Separate Compose interpolation from container environment

A local API must listen on container port 8080 while the host port is selected per developer. A host variable is currently changing both ports and some developers cannot connect. Use the variable only in the published mapping.

```yaml
services:
  api:
    build: .
    ports:
      - "127.0.0.1:${API_HOST_PORT:-8080}:8080"
    environment:
      PORT: "8080"
```

For a developer who uses port 8181, validate with the same variable and Compose files used to start the stack. Check that the local endpoint responds on port 8181 and that service-to-service callers still use `api:8080`.
