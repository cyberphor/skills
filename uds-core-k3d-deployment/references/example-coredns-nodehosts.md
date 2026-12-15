# Check CoreDNS for a missing host alias

A local k3d deployment cannot resolve `host.k3d.internal` from its application pod. Confirm the selected kubeconfig points to the affected local cluster, then read the CoreDNS ConfigMap.

```sh
kubectl -n kube-system get configmap coredns -o yaml
```

Inspect `NodeHosts` for the host alias. Compare the result with DNS resolution from the affected workload if its available tools support the check. Report the missing entry and the failed lookup as evidence for restoring the expected alias in local cluster configuration.
