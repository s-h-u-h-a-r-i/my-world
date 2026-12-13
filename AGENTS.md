# Working in this repository

## Scope and collaboration

- Use the current request to determine the scope. Read the repository's build
  files and documentation for its current tools and conventions.
- Inspect the checkout and Git status before proposing changes. Preserve existing
  edits and staging. Edit files or commit only when explicitly authorized for the
  task. Use Conventional Commits when asked to commit.
- When asked for code in chat, show the layout before a multi-file change and
  provide complete files with exact project-relative paths. Explain what each
  piece owns, its public interface, and any foreseeable changes to callers.

## Engineering

- Group files and folders by shared responsibility. Use names that make code easy
  to locate. Give each module a clear public interface and justify new dependencies.
- Do not preserve an API for compatibility when all its callers are in this
  repository. Update those callers in the same change.
- Use established project and platform capabilities where they meet the need.
  Explain the concrete limitation and trade-offs before proposing a major tool,
  language, or architecture change.
- Keep core behavior testable through explicit inputs and observable outputs.
  Supply time, randomness, and external state explicitly when they affect the
  result. Validate inputs at their boundary.

### Design and ownership

- Design top-down. Before drafting a multi-file change, identify the concepts
  involved, what each owns, and what each needs from the others. Show the
  proposed file layout and responsibilities before the implementation.
- Make entry points read in the language of the project. They should express
  the operation being performed and delegate the implementation to the modules
  that own it.
- Give each rule, reusable definition, and meaningful setting one authoritative
  home. Choose that home by what the information means and why it changes,
  even when it currently has only one caller.
- Name values whose purpose the reader would otherwise have to infer. Put the
  exact values, units, and relevant assumptions at their point of definition.
  Let callers select named definitions.
- Separate rules, state, and presentation where they change for different
  reasons. Give each module an interface that exposes what callers need and
  keeps implementation details private.
- The request defines the outcome. Determine the scope of the changes from
  what it takes to implement that outcome correctly. Refactor existing code
  across modules or crates when the work exposes a misplaced responsibility,
  a duplicated rule, or an interface that cannot support the new use.
- Before drafting, inspect the existing callers and the code that owns the
  behavior. If the new use reveals a flaw in that ownership or interface,
  include the refactor and caller migrations in the same proposal or change.
  A smaller diff is insufficient justification for duplicating behavior or
  leaving a known design flaw in the path being changed.
- When the refactor is broad, show the proposed ownership, affected callers,
  and verification plan before implementation. Preserve behavior outside the
  requested outcome.

### API preconditions

- Before implementing a function, identify what must already be true of each
  argument. Encode those requirements in the parameter types when the language
  can express them.
- If a function immediately rejects a valid state of an argument, review the
  signature. Require the narrower type or capability when callers can establish
  it before the call. Validate dynamic inputs where they enter that type.
- Before finishing, review new and changed public APIs for runtime checks that
  compensate for overly broad parameter types. Explain any requirement that
  must remain a runtime check.

### Error handling

- Return errors for failures that can arise from input, configuration,
  dependencies, or runtime calculations. Preserve the cause and let the caller
  that owns the operation decide whether to recover, retry, or stop.
- When adding context to an error, describe the operation that failed and
  identify the affected item when known. Preserve the original error as the
  cause. State a specific cause only when the error you received establishes it.
- Use a panic in production only for a broken internal invariant that makes
  continued execution unsafe or incorrect. State the invariant at the panic
  site. Review new or changed uses of `unwrap`, `expect`, and assertions against
  this rule.
- When an operation can fail partway through, preserve the last valid state
  until the operation succeeds.

## Verification

- For new behavior, write and run an automated test first. Record its expected
  failure, implement the behavior, and rerun the test. Refactor with the tests
  passing, then rerun the relevant checks. Report what ran and any verification
  limits.
- For physical behavior, state units and modeling assumptions, cite an
  authoritative source, and compare the result against independently known behavior.
- The scope of the request determines what must be reviewed. The first findings
  determine where to start. Before declaring a compliance review complete,
  report which areas and applicable rules were examined, what evidence supports
  the conclusions, and what remains unverified. Include areas that required no
  changes.
- A workspace-wide compliance review must examine the existing directory tree,
  module boundaries, public exports, and caller imports, even if the review
  ultimately finds no structural changes are needed. When asked to fix
  violations, correct any structural violations found and migrate affected
  callers in the same task.
- Before finishing a structural change, inspect the resulting file tree,
  public exports, and caller imports. Correct any mismatch between the
  intended ownership and what those paths communicate.

### Checklist for code delivered in chat

Whenever you provide code in chat, include a brief checklist after the code.
For each item, give concrete evidence, mark it not applicable, or state what
could not be verified. Fix any violation found during the review before delivery.

- **Ownership and layout.** Name the owner of each changed responsibility.
  Confirm that the file tree, public exports, and caller imports reflect it.
- **Scope and callers.** Identify the callers migrated and any shared logic
  reused or refactored. Explain any new dependency.
- **API preconditions.** Name the requirements enforced by types and explain
  the checks that still need to run at runtime.
- **Error handling.** Identify where errors are handled, how their causes are
  preserved, and whether a failed operation leaves the last valid state intact.
  Justify any production panic introduced or changed.
- **Verification.** Report the checks actually run and their results. For new
  behavior, include the expected first test failure. For physical behavior,
  state the units, assumptions, and independent reference used.
- **Delivery.** For a multi-file change, show the layout before the code and
  provide complete files with exact project-relative paths.
