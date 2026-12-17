# Tooling decisions

Last reviewed: 2026-12-17 · catalog snapshot: 2026-12-17 ([claude-code-atlas](https://github.com/NeGitNeGel/claude-code-atlas))

Scored with the atlas decision framework (gates + six criteria). Cozy Farm is Rust + macroquad, ~9k lines,
no crates beyond macroquad, worked on in cloud sessions with `gh`, plus its own agent cycle (`.claude/agents/`,
skill `weekly-cycle`). Read this before adding a plugin, skill or MCP server; re-run when the stack changes.

| Tool | Why it is here | Installed with |
| --- | --- | --- |
| Project agents + `weekly-cycle` skill | The project's own methodology (research, decide, build, review) | `.claude/` in this repo |
| `gh` CLI | GitHub issues, PRs, Actions with no always-loaded tools | environment |

## Considered and not installed
- stack-atlas plugin: this review is its one-off output; installing it would list two skills in every session for no ongoing job.
- rust-analyzer-lsp (score 9, benefit 1): `cargo test`/`clippy` already catch errors; needs `rust-analyzer` added to the cloud setup script and re-indexes macroquad each fresh session. Revisit if compile-error loops get costly.
- gamedev-agent-skills: no macroquad support (Bevy is a different engine); asks for a CLAUDE.md line. Fails fit.
- pixelfx: exports for Godot/Unity/Phaser; our sprites are code-made char grids. Fails fit.
- Context7: macroquad 0.4 is stable and the only dependency.
- GitHub MCP: duplicate of `gh`.
- security-guidance, code-review plugins: offline game, no network or secrets; built-in `/code-review` and `/security-review` already exist.
- Graphify (code graph): already available as a connector; atlas rates it not worth it for small projects. Use only if an index exists.
- Token tools (RTK, Caveman, Ponytail): atlas marks RTK/Caveman avoid on measured results; Ponytail does not run in cloud sessions.
- Claude Code Game Studios, godogen: project templates, not add-ons; would break an existing repo.

## Open finding
- Superpowers is enabled on the account (not in this repo). It injects a ~1k-token "skills are mandatory" block every
  session and is a second methodology next to `weekly-cycle` (atlas conflict rule: one methodology pack). Leo's call.
