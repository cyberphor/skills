# Make a nonroot runtime able to write its state

A disposable smoke test fails with permission denied when the application creates a local cache. The image already runs as UID and GID 10001 and the cache lives in the image filesystem. Assign ownership to that directory before switching users.

```dockerfile
RUN install -d -o 10001 -g 10001 /var/cache/example
USER 10001:10001
ENV CACHE_DIR=/var/cache/example
```

Build and run the intended target with its standard startup command. Confirm that the cache is writable and unrelated files do not need permission changes. If the deployment mounts a volume over the directory, check that the mount provides compatible ownership too.
