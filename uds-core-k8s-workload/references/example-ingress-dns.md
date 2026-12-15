# Check an exposed hostname against ingress

An application is reachable inside the cluster, but a user cannot open its exposed hostname. Confirm that the UDS Package names the expected Service and port. Compare resolution from the affected client with the intended ingress addresses.

The affected client resolves an old ingress address. A client on the current resolver gets the expected address and can open the application. Report both responses and the expected ingress address so the owner can inspect DNS records or resolver caches.
