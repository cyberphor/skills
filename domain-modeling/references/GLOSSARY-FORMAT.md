# GLOSSARY.md Format

## Structure

```md
# Glossary

## Customer

A person or organization that places [orders](#order).

## Invoice

A request for payment sent to a [customer](#customer) after delivery.

## Order

A purchase request from a [customer](#customer). Each order contains one or more [order lines](#order-line).

## Order line

An item and its quantity on an [order](#order).
```

## Rules

* Choose one canonical term for each concept in the project's domain.
* Use `# Glossary` as the title, followed by an alphabetical sequence of `##` term headings in sentence case.
* Put one short paragraph below each term heading.
* Link related glossary terms to their headings with Markdown anchor links, such as `[order line](#order-line)`.

## Single vs multi-context repos

**Single context (most repos):** One `GLOSSARY.md` at the repo root.

**Multiple contexts:** A `GLOSSARY-MAP.md` at the repo root lists the contexts, where they live, and how they relate to each other:

```md
# Glossary Map

## Contexts

- [Ordering](./src/ordering/GLOSSARY.md): receives and tracks customer orders
- [Billing](./src/billing/GLOSSARY.md): generates invoices and processes payments
- [Fulfillment](./src/fulfillment/GLOSSARY.md): manages warehouse picking and shipping

## Relationships

- **Ordering → Fulfillment**: Ordering emits `OrderPlaced` events; Fulfillment consumes them to start picking
- **Fulfillment → Billing**: Fulfillment emits `ShipmentDispatched` events; Billing consumes them to generate invoices
- **Ordering ↔ Billing**: Shared types for `CustomerId` and `Money`
```

The skill infers which structure applies:

- If `GLOSSARY-MAP.md` exists, read it to find contexts
- If only a root `GLOSSARY.md` exists, single context
- If neither exists, create a root `GLOSSARY.md` lazily when the first term is resolved

When multiple contexts exist, infer which one the current topic relates to. If unclear, ask.
