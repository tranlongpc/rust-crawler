# Self-evolving memory

Memory is how the next agent avoids repeating this agent's mistakes. It lives in git, so every change is reviewed like code.

## Files

| File | Holds | Example |
|------|-------|---------|
| `lessons.md` | Gotchas, corrections from the user, things that broke | "`non_blocking` log writer loses lines on exit" |
| `decisions.md` | Settled technical choices with the reason and rejected options | "rusqlite, not sqlx: no tokio" |

Do not store what the code, `git log` or `plans/` already says. Store the *why* and the *non-obvious*.

## Entry format

```
### <short title>
- date: YYYY-MM-DD   hits: 1   status: active
- what: one or two lines, the fact or rule.
- why: what went wrong / what the user said.
- apply: when this matters and what to do.
```

Absolute dates only. One fact per entry.

## When to write (checklist before finishing a task)

1. The user corrected you or rejected an approach → add/update a lesson.
2. Something failed in a non-obvious way (build, test, runtime) and you found the cause → lesson.
3. You chose between two real options (crate, data shape, algorithm) → decision.
4. An existing entry helped you → increment its `hits`.
5. An existing entry was wrong or outdated → fix it or set `status: retired` with a one-line reason. Do not silently delete.

Nothing new learned → write nothing. Empty updates are noise.

## Evolution rules

- **Dedupe**: search the file before adding. Same fact → update the old entry, `hits + 1`.
- **Promote**: a lesson with `hits >= 3`, or one the user states as a rule, moves into `rules/*.md` as a rule. Leave the lesson with `status: promoted → rules/<file>.md`.
- **Retire**: an entry contradicted by current code, or not hit in 6 months, gets `status: retired`. Retired entries are deleted at the next cleanup.
- **Rules change too**: if a rule in `rules/` proves wrong, edit it in the same change and add a lesson explaining why.
- **Size cap**: each memory file stays under ~200 lines. Over the cap → merge related entries, delete retired ones.
- **Conflicts**: newer entry wins over older; user's words win over everything. Record the resolution.

## Commit

Memory edits go in the same commit as the code that taught them, so the reason travels with the change.
