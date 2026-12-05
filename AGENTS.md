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

## Project structure

- Files and folders under the same parent must be siblings in responsibility.
  Name the parent for the responsibility they share. Each child should belong
  at that level of the hierarchy.
- Use folders to group related responsibilities. Choose filenames that let
  someone find a type, rule, or operation without opening the files.
- Keep shared records together and specific kinds together. For example,
  body IDs, inputs, and samples belong under `body/records/`, and stellar
  definitions belong under `body/kinds/star/`.
- Group reusable calculations by the physical responsibility they serve. For
  example, motion and its integration belong under `physics/mechanics/`,
  and thermal emission belongs under `physics/radiation/`.
- Keep Cargo manifests, crate entry points, and module declarations in their
  conventional locations. A `mod.rs` declares its group's modules and exports.
- When proposing a new path, explain why it belongs alongside its siblings.
  List any existing files that would have to move and any public imports
  callers would have to change.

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
