# Design: `action` — write a line about the day's koi into the README

**Issue:** [#101](https://github.com/yalongwastaken/git-koi/issues/101)
**Parent:**
[#100 profile: show the koi in more ways](https://github.com/yalongwastaken/git-koi/issues/100)

---

## What the line says

A single sentence placed under the koi image that tells a visitor what they are
looking at and why the koi looks the way it does today:

```
Cruising today · 13-week streak · 5,212 contributions
```

Three facts, separated by a middle dot (`·`, U+00B7):

| Segment                 | Source                                                             | Example               |
| ----------------------- | ------------------------------------------------------------------ | --------------------- |
| **Behavior phrase**     | `select_behavior(&koi_development)`                                | `Cruising today`      |
| **Active streak**       | `koi_development.streaks.recent` (only if `RecentStreak::Current`) | `13-week streak`      |
| **Total contributions** | `koi_development.total_contributions`                              | `5,212 contributions` |

The streak segment is **omitted entirely** when there is no active current
streak (streak ended or never started), keeping the line short and always
truthful:

```
Deep resting today · 802 contributions
```

### Behavior phrases

The five behaviors map to present-participle phrases that read naturally in a
one-line sentence:

| `Behavior` variant | Phrase                  |
| ------------------ | ----------------------- |
| `DeepRest`         | `Deep resting today`    |
| `Rest`             | `Resting today`         |
| `SurfaceFeeding`   | `Surface feeding today` |
| `Dart`             | `Darting today`         |
| `Cruise`           | `Cruising today`        |

These are distinct from the existing `describe_behavior` mapping (`"deep rest"`,
`"cruise"`, …) used in the preview HTML caption. Both can coexist.

### Contributions formatting

Contributions are formatted with comma thousands separators for readability:
`5212` → `5,212`, `100000` → `100,000`. No external locale dependency — the
formatting is a small private helper.

### Streak count

`RecentStreak::Current(weeks)` holds a `Vec<ContributionWeek>`. Its length is
the streak in weeks:

- `1` week → `1-week streak`
- `13` weeks → `13-week streak`

`RecentStreak::Ended` and `None` → streak segment omitted.

---

## Where the facts come from

All facts already exist after the `render` step runs. The snapshot is already
collected; `derive_koi_development` and `select_behavior` are already called
inside `render_day`. No new I/O or collection is needed.

The line is generated during `render` and written to **`koi-line.txt`** in the
output directory (alongside `koi.gif`, `koi.png`, `preview.html`). The Action's
README-patching step reads it from there.

---

## Marker format

HTML comments on their own lines, so they are invisible in the rendered README:

```markdown
<!-- koi-line:start -->

Cruising today · 13-week streak · 5,212 contributions
<!-- koi-line:end -->
```

Design rationale:

- HTML comments are the established convention for automation markers in GitHub
  READMEs (used by github-readme-stats, waka-readme, and others).
- The `koi-line:` namespace avoids collisions.
- The `:start` / `:end` suffix is immediately readable.
- Content between the markers is exactly one line — no nested structure needed.

---

## Whether it is opt-in

**Opt-in.** The Action has never edited the README, and changing that default
would silently add a commit step to every existing workflow. Users opt in by
doing two things:

1. **Adding the markers to their `README.md`** in the position they want the
   line to appear.
2. **Setting the `readme-path` input** in their workflow's `git-koi` step.

If `readme-path` is empty (the default), the README update step is skipped
entirely. The `koi-line.txt` file is always written to the output directory
regardless, so library and CLI users can consume it outside the Action if they
want.

---

## Changes required

### `src/main.rs` (Rust binary)

| Change                                                     | Detail                                                                      |
| ---------------------------------------------------------- | --------------------------------------------------------------------------- |
| New import                                                 | `use git_koi::koi::{KoiDevelopment, RecentStreak, derive_koi_development};` |
| New function `compose_koi_line(behavior, koi_development)` | Produces the line string                                                    |
| New helper `format_contributions(n: u64) → String`         | Comma thousands separator                                                   |
| `render_day` return type                                   | `[(&'static str, Vec<u8>); 3]` → `[…; 4]`                                   |
| Fourth output file                                         | `("koi-line.txt", format!("{line}\n").into_bytes())`                        |

The line generation is intentionally in `main.rs`, not in the library. It is a
presentational string for the CLI/Action and not part of the deterministic
rendering pipeline documented in `lib.rs`.

### `action.yml` (GitHub Action)

| Change                            | Detail                           |
| --------------------------------- | -------------------------------- |
| New input `readme-path`           | `default: ""` — empty means skip |
| New step "Update the README line" | `if: inputs.readme-path != ''`   |

The new step reads `koi-line.txt` from the output directory and patches the
README in-place using `awk`, replacing everything between the markers:

```bash
koi_line=$(cat "$KOI_OUTPUT_DIR/koi-line.txt")
awk -v line="$koi_line" '
  /<!-- koi-line:start -->/ { print; in_section=1; print line; next }
  /<!-- koi-line:end -->/ { in_section=0 }
  !in_section { print }
' "$KOI_README_PATH" > "$KOI_README_PATH.tmp" \
  && mv "$KOI_README_PATH.tmp" "$KOI_README_PATH"
```

If the markers are absent the file passes through unchanged. `awk` is available
on every supported runner (Linux, macOS, Windows via Git Bash).

### `examples/profile-workflow.yml`

The commit step currently stages only `koi/koi.gif`. When `readme-path` is set,
the README also changes. Add a comment in the example showing how to extend the
commit step:

```yaml
# If you set readme-path above, also stage and commit README.md:
#   git add koi/koi.gif README.md
```

The default example remains unchanged.

### `tests/render_command.rs`

Extend the existing default-render test
(`render_writes_the_days_loop_still_and_preview_as_the_renderer_draws_them`) to
assert:

- `koi-line.txt` exists in the output directory.
- Its first line starts with `"Resting today"` (the test forces a `Rest`
  behavior via two quiet weeks).
- It contains `"contributions"`.
- It ends with a newline.

The failure test (`a_failed_render_exits_one_and_keeps_the_previous_files`)
expects exactly three pre-existing files and checks the count stays at three
after a failed run; this is unaffected because the render fails before writing
any file.

### `CHANGELOG.md`

Add under `## [Unreleased] → ### Added`:

```
- `git-koi render` writes `koi-line.txt` to the output directory: one line
  describing the day's koi, such as "Cruising today · 13-week streak · 5,212
  contributions". The Action's new `readme-path` input patches that line into a
  README between `<!-- koi-line:start -->` and `<!-- koi-line:end -->` markers;
  leave it empty (the default) to skip the README update.
```

---

## What is NOT changing

- The library public API (`lib.rs`) — no new exports, no version bump required.
- The behavior of `render` when `readme-path` is not set — the three existing
  files are written exactly as before; `koi-line.txt` is simply added alongside
  them.
- The commit step in the example workflow — it stays as `git add koi/koi.gif`.
- The `collect` step — no changes.

---

## Open questions resolved

| Question (from issue)     | Decision                                                             |
| ------------------------- | -------------------------------------------------------------------- |
| What the line says        | `{behavior today} · {N-week streak ·} {contributions} contributions` |
| Opt-in or default?        | Opt-in via `readme-path` Action input                                |
| Where the facts come from | Existing `render_day` pipeline, written to `koi-line.txt`            |
| Marker format             | `<!-- koi-line:start -->` / `<!-- koi-line:end -->`                  |
