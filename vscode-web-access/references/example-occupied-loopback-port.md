# Start on a different loopback port

A local VS Code server cannot bind port 8020 because another service already listens there. Leave that service running and select an available port, such as 8021.

```sh
code serve-web --host 127.0.0.1 --port 8021 --default-folder "/home/sam/projects/notes"
```

Use the URL emitted by this process. Check that its port is 8021 and Explorer shows `notes`. Stop the VS Code server when finished by pressing Ctrl+C in its terminal.
