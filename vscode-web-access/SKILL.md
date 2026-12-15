---
name: vscode-web-access
description: Sets up local VS Code access in a browser. Use when asked to open a local VS Code workspace in a browser on the same computer.
compatibility: Requires the Visual Studio Code CLI with serve-web support, a terminal, and a web browser. First launch can require internet access to download the editor components.
metadata:
  author: Victor Fernandez III
---

## Start VS Code

1. Open a terminal in the environment that contains the workspace files. For files in WSL, open a WSL terminal.
2. Run `code serve-web --help` to check for `serve-web` support. If `code` lacks this command, use the standalone CLI by its full path. If needed, download the CLI for the terminal's operating system and architecture. [Visual Studio Code downloads](https://code.visualstudio.com/Download)

Start VS Code on `127.0.0.1` with an available port. Use `--default-folder` with the absolute workspace path to open that folder automatically. [VS Code CLI options](https://github.com/microsoft/vscode/blob/main/cli/src/commands/args.rs#L2466)

```bash
code serve-web --host 127.0.0.1 --port 8020 --default-folder "/path/to/project"
```

If VS Code prompts for its server license terms, let the user review and accept them. Keep the terminal running while using the editor.

## Open and Verify the Workspace

1. Open the full URL printed after `Web UI available at` in a browser on the same computer. Include the connection token from the printed URL. Keep the token private. [VS Code startup URL](https://github.com/microsoft/vscode/blob/main/cli/src/commands/serve_web.rs#L2431)
2. Confirm that the Explorer shows the intended workspace. Open an existing file to check that the editor can read it.
3. If the port is in use, start VS Code on another available port. If the service works in WSL and the Windows browser cannot connect, use the [WSL port forwarding skill](../wsl-port-forwarding/SKILL.md) to check Windows localhost access.
4. To stop VS Code Web, press `Ctrl+C` in the terminal that started it.

## Examples

* [Open a WSL workspace](references/example-wsl-workspace.md)
* [Open a desktop workspace from its CLI](references/example-desktop-workspace.md)
* [Start on a different loopback port](references/example-occupied-loopback-port.md)
