---
name: wsl-port-forwarding
description: Restores Windows localhost access to services running in Windows Subsystem for Linux (WSL). Use when a Windows client times out, gets a connection error, or reaches the wrong service on a port that works inside WSL.
compatibility: Requires a Windows host running WSL 2 and access to Linux and Windows shells. Uses curl, ss, ip, PowerShell, and netsh. Changing a Windows port proxy rule requires administrator privileges.
metadata:
  author: Victor Fernandez III
---

Restore access to a service in WSL 2 from `localhost` on the Windows host. Keep a local development server on its loopback address when the user only needs access from that host.

## Identify the Fault

1. Identify the WSL distribution, the service, and the expected port and protocol. Use the project's normal start command if the service needs to start.
2. In WSL, check the listener with `ss -ltnp`. For HTTP, request the expected path with Linux `curl` and a short timeout. If the request fails, check the service and its logs first.
3. Request the same path with Windows `curl.exe`. Test `localhost` and `127.0.0.1` if one fails. Use `--noproxy "*"` for these checks. If the Windows request reaches the expected service, check the browser URL and proxy settings.
4. If the WSL request works and the Windows request fails, check Windows listeners with `Get-NetTCPConnection` and identify their owners with `Get-Process`. List manual forwarding rules with `netsh.exe interface portproxy show all`. Look for a rule that listens on the affected port and address, including wildcard listeners.
5. Check the networking mode with `wslinfo --networking-mode` when available. In NAT mode, check the current WSL IPv4 address with `ip -4 route get` using the default gateway as the destination. Check `localhostForwarding` under `[wsl2]` in `%USERPROFILE%\.wslconfig`. It defaults to `true` in NAT mode and is ignored in mirrored mode. [Microsoft WSL configuration](https://learn.microsoft.com/windows/wsl/wsl-config)

A rule is stale when evidence shows that it was for this service and its destination no longer serves it. Use the rule's destination, the current WSL address, and the Windows request results to establish this. Preserve rules for other services and ports.

## Restore Localhost Access

1. When a stale manual rule blocks built-in forwarding, record its address family, listen address and port, and destination address and port. Remove that single rule from an elevated Windows shell with the matching `netsh interface portproxy delete` command. [Microsoft netsh interface reference](https://learn.microsoft.com/windows-server/administration/windows-commands/netsh-interface#interface-portproxy)
2. Retest from Windows. If Windows still cannot reach the service, restart only the affected WSL service with its normal start command. Wait for the WSL listener to return so WSL can register the fresh listener.
3. If the port still fails, use the Windows listener and its owner to guide the next check. If a different Windows service owns the port, identify the conflict before changing the service or port. If NAT mode has `localhostForwarding=false`, address that setting with the user before restarting WSL. A WSL shutdown stops all running distributions. [Microsoft WSL networking](https://learn.microsoft.com/windows/wsl/networking)

## Verify the Fix

1. Confirm that the service responds inside WSL on the requested port.
2. Confirm that the Windows client receives the expected response at `localhost`. For HTTP, verify the expected page or response body as well as the status code.
3. Report the working Windows URL, the cause, and the change. State whether the service is running and give its normal start command.

## Examples

* [Remove a stale Windows port proxy rule](references/example-stale-portproxy-rule.md)
* [Identify a service that stopped inside WSL](references/example-service-not-listening.md)
* [Isolate a Windows browser proxy problem](references/example-windows-browser-proxy.md)
