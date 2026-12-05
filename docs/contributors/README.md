# Contributors

Welcome to Orderflow! This section helps contributors make changes that are understandable, bounded,
compatible, and reviewable. It explains the project's expectations, offers a
workflow contributors can adapt, and provides a route through the architecture,
source, tests, and public references.

The workflow is a suggestion, not a required sequence. The project rules in
[`CONTRIBUTING.md`](https://github.com/gregorian-09/orderflow/blob/main/CONTRIBUTING.md), relevant API contracts, and review
requirements remain authoritative regardless of a contributor's preferred
tools or process.

## Pages

- [Contribution Guidelines and Suggested Workflow](contribution-guidelines-and-workflow.md)
- [Codebase Map and Learning Path](codebase-map-and-learning-path.md)
- [Build and Verification](build-and-verification.md)
- [Documentation and Release Workflow](documentation-and-release-workflow.md)
- [Generated Documentation Coverage Inventory](generated/coverage-inventory.md)

## A practical route through the project

Start with [What Orderflow Does](../concepts/system-and-data-flow.md), then
read [Workspace and Crate Responsibilities](../architecture/workspace-and-crate-responsibilities.md).
Follow the [Codebase Map and Learning Path](codebase-map-and-learning-path.md)
to trace one market-data flow and one execution flow through their contracts,
implementations, and tests. Use [Build and Verification](build-and-verification.md)
to select checks for a change, and return to the relevant API and operational
pages whenever implementation details are unclear.
