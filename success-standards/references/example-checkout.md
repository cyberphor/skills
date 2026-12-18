# Checkout completion before rounding

In this example, the developer accepts at most one unpaid checkout per ten starts across the weekly cohort.

* **Metric** — Percentage of distinct production checkout IDs started in a Monday-to-Monday UTC week that receive payment within 24 hours
* **Rule** — Accept when 100 × paid IDs / started IDs ≥ 90%. Wait for the full payment window
* **Boundary cases** — 8,999 of 10,000 fails at 89.99%, even if the display rounds to 90%. Both 9,000 and 9,001 pass
* **Agreement** — The developer approved the unrounded comparison in decision C1 for weeks starting on or after 2 March 2026
