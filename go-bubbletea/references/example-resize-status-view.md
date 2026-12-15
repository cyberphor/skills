# Render a narrow terminal view

A status view prints a list and a fixed-width detail panel. At narrow widths the detail panel overlays the list. Store the reported size in the model when a window-size message arrives. Have `View` show a single column at narrow widths and both panels when space permits.

Feed narrow and wide size messages to the same model and verify that the essential status text remains visible in both layouts. In an interactive check, resize the terminal twice and verify that the layout recovers and the terminal is restored on quit.
