# Isolate a Windows browser proxy problem

The Linux preview responds on its expected port 8000, but the Windows browser times out. Test the same URL from Windows with proxy use disabled.

```powershell
curl.exe --noproxy "*" --max-time 3 http://localhost:8000/
```

The Windows request returns the expected page, showing that localhost forwarding reaches the intended service. Check the browser's proxy or launch settings for the loopback URL. After an authorized browser setting changes, open the exact URL again and verify the response.
