# Agent notebook (untracked, never committed)

Private working memory for agents on this repo. `/docs/` is git-ignored
(anchored rule). If this folder is missing, run `cargo xtask ai-docs-init`.

| File | Purpose |
|---|---|
| `PLAN.md` | Milestones with status, next actions |
| `DECISIONS.md` | Append-only ADR log (D-001…) |
| `OPEN_QUESTIONS.md` | Questions for the human + assumed default |
| `PROGRESS.md` | Append-only dated log: changed / verified / next |
| `CPUI_NOTES.md` | Verified CPUI API facts per version + source |
| `COMPAT_AUDIT.md` | Phase 0 audit output |
| `RESEARCH/` | Prior-art notes and experiments |
| `SCRATCH/` | Throwaway work |

Rules: never paste secrets; decisions that matter to users get promoted to
`sites/docs/`; no tracked file may reference paths in this notebook.
