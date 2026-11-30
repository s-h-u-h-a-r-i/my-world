# Repository guidance

This file provides shared engineering guidance. Keep personal preferences, product
specifications, task status, and conversation history outside it.

## Approach

- Inspect the existing implementation before proposing changes.
- Distinguish confirmed requirements from assumptions and proposals.
- Keep changes focused on the task. Introduce abstractions when they solve a
  concrete problem rather than anticipating every possible future feature.
- Explain significant design choices through their responsibilities and trade-offs.

## Structure and boundaries

- Organize code around coherent responsibilities. Names and folder boundaries
  should make ownership clear.
- Keep sibling modules at comparable levels of abstraction and make dependencies
  intentional.
- Apply file and module conventions consistently. Split files when doing so
  clarifies responsibilities; avoid both catch-all modules and unnecessary nesting.
- Separate domain state and rules from input handling and visual representation.
  Keep core behaviour testable independently of the interface.
- Give authoritative state a clear owner. Derived representations should follow
  that state rather than become competing sources of truth.
- Evaluate existing patterns before extending them; existing placement alone does
  not establish that a boundary is correct.

## Values and configuration

- Centralize shared definitions and keep usage-specific choices with their owners.
  For colours, distinguish palette values from their semantic uses.
- Name tuning values clearly and document units or intent where useful.
- Avoid unexplained literals without obscuring ordinary arithmetic behind needless
  constants.

## Verification

- Test observable behaviour, important boundaries, and interactions between systems.
- Prefer deterministic tests with controlled inputs and time where practical.
- Use automated checks for logic and integration, and manual checks for appearance
  and interaction feel when needed.
- Verify dependency APIs against the version in use.
- Run checks appropriate to the change. Report what was actually verified and any
  remaining uncertainty.
