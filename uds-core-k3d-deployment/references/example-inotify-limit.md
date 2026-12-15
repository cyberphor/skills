# Check a suspected inotify instance limit

Several WSL processes report that file watches cannot start during local cluster setup. Identify the exact error, then read the configured per-user instance count on the affected WSL distribution.

```sh
sysctl -n fs.inotify.max_user_instances
```

Compare instance use by the relevant user with this limit using local process evidence. Also check available file descriptors and the watch limit if the error is ambiguous. Report exhaustion when the measured count and the process error agree.
