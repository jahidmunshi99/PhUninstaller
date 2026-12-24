# 0007: The plan stays in the engine

- **Date:** 2026-12-24
- **Status:** Proposed

## Context

The interface shows a plan and the user selects items. If the interface sends the plan back, the engine must check every path, key and command again to be sure that it created them.

## Decision

The engine stores the plan. The interface receives a copy and sends back the plan's id and the ids of the selected items. Paths and commands never travel from the interface to the engine.

## Consequences

- A mistake or an attack in the interface can at most select items the user could already see.
- The number of cases to test becomes smaller.
- Plans need an end time and are valid once.

## Alternatives

| Alternative | Why not |
|---|---|
| Send the plan back and compare it | Works only if no field is forgotten in the comparison |
