# My World

My World is a first-person universe simulator built in C++ with Unreal Engine 5.
The long-term goal is to travel between solar systems, walk on planets, and
visit inhabited places. What players do on those worlds is an open design choice.

## Starting scope

The first experience is flying through space and seeing stars from the observer's
position. Thrust changes velocity, a free observer coasts in the absence of a net
force, and looking around is independent of travel direction. Stars emit light
according to their properties and appear as points or resolved disks depending
on apparent size. Work on the behavior currently requested. Bring in planet
surfaces and civilization systems when they become part of an agreed milestone.

## Engineering

- Write production behavior in C++. Use Unreal's existing systems for engine
  responsibilities such as input, cameras, rendering, and asset editing.
- Follow Unreal's naming and project conventions. Group related responsibilities
  under descriptive folders. Introduce a module when it has a clear boundary
  and explain the role of any new dependency.
- Keep simulation rules callable with explicit inputs and time steps. Test those
  rules without a viewport or a real-time clock. Connect them to Unreal's
  ticking, input, and rendering where the game runs them.
- Drive behavior from validated body and universe data. Apply the same rules to
  any number of bodies. Keep editable parameters with the data that owns them.
  Use explicit units and explain constants, conversions, and approximations.
- Learn and measure within the C++ and Unreal implementation. Consider Rust
  when there is a concrete limitation it would address. Describe the evidence,
  expected benefit, and integration cost before proposing a change of language.

## Working with the maintainer

- Inspect the checkout and Git status before proposing changes. Preserve existing
  edits and staging. Edit files or create commits only when asked. Use
  Conventional Commits when asked to commit.
- When asked for code in chat, show the layout before a multi-file change and
  provide complete files with exact project-relative paths. Explain what each
  piece owns, its public interface, and any foreseeable changes to callers.
- For new behavior, write and run an automated test first. Record its expected
  failure, implement the behavior, and rerun the test. Refactor with the tests
  passing. If a check needs an Unreal build or editor session that is unavailable,
  report that limit and what was actually verified.
- For physical behavior, cite an authoritative source and compare against a
  known result. Describe which parts of the model are gameplay or display choices.
