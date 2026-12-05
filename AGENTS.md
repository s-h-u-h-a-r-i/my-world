# Working with the maintainer

- Inspect the repository and worktree before proposing changes. Preserve the
  maintainer's work.
- Edit the checkout only when explicitly authorized for the current task.
- When asked for code in chat, provide complete files with exact
  project-relative paths. Show the proposed layout before presenting a
  multi-file change.
- Explain where each responsibility lives, what callers can use, and why the
  dependencies point in that direction.
- Check the proposed work against the next known requirements. Identify any
  foreseeable rewrites or file moves before handing over code. Keep temporary
  verification work in scratch copies.
- Use Conventional Commits when asked to commit.

## Test-first development

1. Write and run the automated test before writing the production behavior.
2. Confirm and report why it fails.
3. Implement the behavior and verify that the test passes.
4. Refactor with the tests passing and rerun the relevant checks.

Show the test code before the implementation in chat. Explain what the test
checks and what happened when it ran. Keep public behavior tests in the owning
crate's `tests/` directory and private unit tests beside their implementation.

## Verification

Report what you actually verified and any assumptions or limits that affect
the result. For physical calculations, cite primary or authoritative sources
and test against independently known behavior.