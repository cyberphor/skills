# Remove a Stale Windows Port Proxy Rule

A MkDocs preview starts with `make` in WSL and serves the expected page at `127.0.0.1:8000`. The same page times out in Windows. The addresses below are examples. Use the actual listen address, listen port, and destination from the affected machine.

## Compare WSL and Windows

Run these commands in WSL. `curl.exe` runs the Windows client through WSL interoperability.

```bash
ss -ltnp 'sport = :8000'
curl --noproxy '*' --max-time 5 -sS http://127.0.0.1:8000/
curl.exe --noproxy '*' --max-time 5 -sS http://localhost:8000/
wslinfo --networking-mode
ip -4 route show default
```

The WSL request returns the MkDocs page. The Windows request times out. The mode is `nat`, and the default gateway is `172.24.32.1`. Run `ip -4 route get 172.24.32.1` in WSL. In this example, the route shows `src 172.24.32.10` as the current WSL IPv4 address.

Run these commands in Windows PowerShell to identify the listener and inspect Windows port proxy rules.

```powershell
Get-NetTCPConnection -LocalPort 8000 -State Listen -ErrorAction SilentlyContinue |
    Select-Object LocalAddress, LocalPort, OwningProcess
netsh.exe interface portproxy show all
```

The IPv4-to-IPv4 table shows an old rule for this preview.

```text
Listen address  Listen port  Connect address  Connect port
0.0.0.0         8000         172.20.80.14     8000
```

## Remove the Rule and Retest

Run the removal in an elevated Windows PowerShell session after confirming that this is the obsolete rule for the preview.

```powershell
netsh.exe interface portproxy delete v4tov4 listenaddress=0.0.0.0 listenport=8000 protocol=tcp
netsh.exe interface portproxy show all
```

Test `http://localhost:8000/` again from Windows. If it still fails, stop the preview and run `make` again in WSL. After MkDocs reports that it is serving, run this from Windows PowerShell.

```powershell
curl.exe --noproxy '*' --max-time 5 -fsS -w '\nHTTP %{http_code}\n' http://localhost:8000/
```

Confirm that Windows receives HTTP 200 and the expected MkDocs page. If the prior rule is needed for rollback, restore that exact mapping from an elevated Windows shell.

```powershell
netsh.exe interface portproxy add v4tov4 listenaddress=0.0.0.0 listenport=8000 connectaddress=172.20.80.14 connectport=8000 protocol=tcp
```
