# Find a service selector mismatch

A chart upgrade leaves an application with ready pods but no endpoints on its UDS-exposed service. Compare the Zarf component and chart, the UDS Package service declaration, the deployed Service selector, and the ready pod labels.

The deployed Service selects `app=records` and the new pods carry `app=records-api`. Check that the service has no ready endpoints. Report both label values and the chart values that produce them so the deployment owner can align the selector and pod labels.
