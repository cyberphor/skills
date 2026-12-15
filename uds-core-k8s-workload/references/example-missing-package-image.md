# Trace a pod image-pull failure

A new application pod stays in `ImagePullBackOff`. Read its recent events for the requested image reference and registry response. Compare the reference to the image declared in the Zarf package and to the image actually present in the deployment registry.

The event reports a missing manifest for the application's expected digest, and the registry only holds the older digest. Report the image digest, the package or chart that requests it, and the first failed pull event. The deployment owner can use those details to publish or select the intended image.
