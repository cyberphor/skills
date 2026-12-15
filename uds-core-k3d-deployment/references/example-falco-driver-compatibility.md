# Assess a Falco driver error on WSL

A Falco pod restarts and its logs report driver initialization errors. Read the pod's previous logs and inspect the effective deployment configuration for the selected driver. In the same WSL distribution, record the kernel release.

```sh
uname -r
```

Compare the deployed Falco version and driver with their supported kernel requirements. Report the observed driver, kernel, and startup error together. If the evidence points to an unsupported combination, identify a supported driver or kernel for the deployment owner to evaluate.
