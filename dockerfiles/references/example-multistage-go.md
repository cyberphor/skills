# Build a small Go runtime image

A pure-Go HTTP service builds from the module root and writes logs to standard output. Keep its compiler in a named build stage and copy the resulting binary into a Debian runtime image.

```dockerfile
FROM golang:1.24-bookworm AS build
WORKDIR /src
COPY go.mod go.sum ./
RUN go mod download
COPY . .
RUN CGO_ENABLED=0 go build -o /out/service .

FROM debian:bookworm-slim AS runtime
COPY --from=build /out/service /usr/local/bin/service
USER 10001:10001
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/service"]
```

Use the Go and base-image versions approved for the actual project. Build with its normal platform and build context. Start a disposable container and verify the request path, exit behavior, and UID. If the service makes TLS requests, explicitly verify the certificate bundle in the runtime image and install the approved bundle if needed.
