# Identify a service that stopped inside WSL

A local preview should serve HTTP on port 8000. The Windows browser reports a connection error. From WSL, check the listener and request the exact HTTP path.

```sh
ss -ltnp
curl --noproxy '*' --max-time 3 http://127.0.0.1:8000/
```

No listener is present and Linux curl fails to connect. Inspect the preview's logs and, within the user's task, start it with its normal project command. Confirm the intended response inside WSL and then repeat the request from Windows to verify localhost access.
