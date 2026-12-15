# Ignore an outdated search result

A search interface launches a command for each submitted query. A slow result for the old query can arrive after the new results appear. Capture a request number and the query in each command, then include the request number in its result message.

When `Update` receives results, apply them only if their request number matches the current search. Keep the running state and error visible for the active request. In a deterministic model test, deliver request 2 before request 1 and check that the rendered result still belongs to request 2.
