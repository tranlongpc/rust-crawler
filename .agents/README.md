# Agent OS

Operating rules for any AI agent working in this repo (Claude Code, Codex, Cursor...).
`AGENTS.md` and `CLAUDE.md` at the repo root point here.

## Boot sequence (every session)

1. Read this file.
2. Read `memory/lessons.md` and `memory/decisions.md`. They override your defaults.
3. Read the rule file for the area you will touch:
   - any file under `src/` → `rules/structure.md`
   - any UI (`templates/views/`, `templates/components/`, `templates/layouts/`) → `rules/components.md`
4. Read the active plan in `plans/` if the task belongs to one.

## Work loop

1. **Locate** the right layer (`rules/structure.md`) before writing code.
2. **Reuse** before writing: stdlib → `gpui_kit` → existing module → new code.
3. **Change** the smallest diff that works. Match the style of neighbouring code.
4. **Verify**: `cargo test` and `cargo clippy --all-targets` must pass. UI change → add or update a `#[gpui_kit::test]`.
5. **Remember**: run the memory checklist in `memory/README.md` before you finish.

## Precedence

User's message > `memory/` > `rules/` > `plans/` > agent defaults.
If two sources conflict, follow the higher one and record the conflict in `memory/lessons.md`.

## Layout

```
.agents/
├── README.md            this file: boot sequence, work loop
├── rules/
│   ├── structure.md     where code goes, dependency direction, naming
│   └── components.md    how to build and use UI components
└── memory/
    ├── README.md        how memory is written, promoted and pruned
    ├── lessons.md       gotchas and corrections learned while working
    └── decisions.md     settled technical choices and why
```

## Project facts

- Rust desktop app, edition 2024, toolchain pinned in `rust-toolchain.toml` (1.100.0).
- UI: `gpui-kit` 1.1 (GPUI + `gpui-component`). Never add `gpui` or `gpui-component` as direct deps.
- Runtime data lives in `data/` and `logs/` at project root in debug; release uses `~/.crawler/`. Paths come from `xcore::libs::paths::root()` / `dir()`.
- UI text is Vietnamese. Code, comments in English or Vietnamese — follow the file you edit.
