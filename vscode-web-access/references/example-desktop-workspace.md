# Open a desktop workspace from its CLI

The workspace lives at `/home/sam/projects/ledger` on the same Linux computer as the browser. Confirm that the installed `code` CLI supports `serve-web`, then select an available loopback port.

```sh
code serve-web --host 127.0.0.1 --port 8020 --default-folder "/home/sam/projects/ledger"
```

Open the full URL printed by the CLI, including its connection token. Verify that Explorer shows `ledger` and can open an existing file. Keep the CLI process running for the session.
