# Production Search System Definition

## System and boundary

Production search covers requests received by the search gateway and results returned to users. It excludes indexing and internal development tools.

## Purpose

Help users find relevant items in the production catalog.

## Users and stakeholders

* Users searching the catalog
* Product and operations teams

## Desired outcomes

* Users receive relevant results for valid queries
* Search responses remain within the agreed latency target

## Capabilities

* Accept and validate search queries
* Retrieve and rank catalog items
* Return results and report request outcomes

## Assumptions and open questions

* The catalog is supplied by a separate indexing system
* The developer must define the latency target and relevance criteria

## Developer agreement

Pending review
