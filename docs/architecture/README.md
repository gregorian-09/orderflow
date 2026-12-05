# Architecture

These pages explain which layer owns each responsibility and follow the
runtime paths through the source. They describe the current implementation,
including where the market-data and execution planes meet at the host while
keeping separate state and failure rules.

## Pages

- [Workspace and Crate Responsibilities](workspace-and-crate-responsibilities.md)
- [Market-Data Processing Path](market-data-processing-path.md)
- [Execution and OMS Path](execution-and-oms-path.md)
- [Persistence and Recovery Boundaries](persistence-and-recovery-boundaries.md)
- [Ownership, Concurrency, and Failure Boundaries](ownership-concurrency-and-failure-boundaries.md)

## How to read the diagrams

Arrows show a responsibility or data handoff, not necessarily a direct
function call. A dotted boundary marks a host decision or separately managed
component. Follow the inline source links to the defining type or operation
for implementation details.
