# How to Open a WSL Workspace in a Windows Browser

In this example, the Linux VS Code CLI is at `~/vscode-cli/code`. The workspace is at `~/projects/example`.

Run these commands in WSL.

```bash
~/vscode-cli/code serve-web --help
~/vscode-cli/code serve-web --host 127.0.0.1 --port 8020 --default-folder "$HOME/projects/example"
```

1. Copy the full URL that starts with `http://127.0.0.1:8020` from the terminal. Include its `?tkn=` query parameter.
2. Open the URL in a Windows browser. Check that the Explorer shows the `example` folder.
