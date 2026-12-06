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
- Keep simulation behavior testable with explicit inputs and time steps,
  independently of a window or wall clock. Validate inputs at their boundary.

## Verification

- For new behavior, write and run an automated test first. Record its expected
  failure, implement the behavior, and rerun the test. Refactor with the tests
  passing, then rerun the relevant checks. Report what ran and any verification
  limits.
- For physical behavior, state units and modeling assumptions, cite an
  authoritative source, and compare the result against independently known behavior.
