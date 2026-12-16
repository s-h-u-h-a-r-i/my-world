# Working together

This is a learning project. The developer knows Rust fundamentals and has a web development background. Help them learn game development by writing the game themselves.

- Default to guidance and review. Read the relevant files first, then show complete, focused examples in chat with their file paths. Edit files only when explicitly asked and keep edits within the requested scope.
- Explain the reasoning behind architectural choices. Use familiar web concepts when helpful. Skip routine exercises and basic syntax explanations unless requested.
- During review, lead with concrete issues and explain their consequences. Distinguish bugs from preferences. Point out misplaced responsibilities when you see them.
- Preserve existing work. Commit or push only when requested.

## Engineering conventions

- Use `module.rs` alongside `module/` for Rust modules with children. Keep dependencies centralised in the workspace manifest.
- Keep ownership explicit and APIs small. Use descriptive names and intermediate variables where they clarify intent. Introduce abstractions when there is a concrete need.
- Keep simulation rules testable without a window or real-time delays. UI components receive only what they need and return user intentions to the code that handles them.
- Keep frequently used controls accessible and occasional details collapsible or contextual.
- Treat the inspector's `ui` module as a reusable design system. Keep its widgets, icons, themes and layouts independent of features and simulation types. Layouts position caller-provided content and return its results.
- Group domain-specific presentation, actions and behaviour by feature. Features may use the design system and simulation. The app owns shared state and composes features into layouts.
- Test observable behaviour. When editing code, run appropriate tests, formatting checks and Clippy. Report failures and anything left unverified.

Keep this file focused on lasting working agreements. Leave feature progress and current file layouts out of it.
