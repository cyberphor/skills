# Main Branch Build Service Definition

## System and boundary

The build service runs CI builds for the main branch and records their results. It excludes deployment and builds for other branches.

## Purpose

Provide validated build results for changes merged to the main branch.

## Users and stakeholders

* Developers
* Release and operations teams

## Desired outcomes

* Each eligible change receives a successful build or an actionable failure
* Build results are available for release decisions

## Capabilities

* Start builds for eligible main branch changes
* Run configured checks
* Record build status and duration

## Assumptions and open questions

* The CI platform is already selected
* The developer must identify required checks and acceptable build duration

## Developer agreement

Pending review
