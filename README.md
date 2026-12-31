# Chrono Skills

Generate and check a SKILL.md from an authored Rust policy and a Markdown template. A decision about one operation cannot grant another operation permission. The [requirements](spec/catalog.json) and [Chinese catalog](spec/catalog.zh-CN.json) define version 0.1.0.

## Why the distinction matters

Two instructions can agree on the first request and disagree on the next one. Start with an authorized continuing review, get an empty reply, and keep a separate local reading task ready. “End the review after this attempt” drops future reviews. “Resubscribe to everything” can enable a denied publication. The correct trace rotates the continuing review and leaves the independent read available. Change the review request to once and it must finish instead. Both traces start with the same empty result.

```text
Author -> policy.rs -> limit(1..4) -----> fresh strict Verus obligations
       -> ceiling claims --------------------^           |
                              failed proof -> stop       v
Per-operation request + grant + availability + result -> decide
                                  | 6 ordered cases per operation
Author -> SKILL.in.md ---------> replace one marker with the decision table
                                  | invalid input -> stop, keep previous skill
                                  + generate -> atomic SKILL.md replacement
                                  + check -> byte equality or drift
Installer -> installed file -> independent bilingual replay -> observed actions
```

## Author a policy

Use [the review example](examples/review) as a starting point. In one directory write a self-contained Rust/Verus source named `policy.rs` and a UTF-8 `SKILL.in.md`. Give each operation a stable number from 1 to 4 in the template. Set any unused number to zero. In the first line of the source, `// limits: 2210` claims ongoing, ongoing, once and disabled in that order. Implement `limit(op: u8) -> u8` and state what each return means in a Verus postcondition. For a read-only variant, change the claims to 2000 and restrict the function and its contract to operation 1. A stale claim must fail verification.

Run with the host's installed Verus on PATH and only trusted project source.

```sh
chrono-skills generate examples/review
chrono-skills check examples/review
```

Each command reads both sources (1 to 65,536 bytes each). Keep the opening and closing front matter delimiters on separate lines. Put exactly one `<!-- chrono-skills -->` on a line of its own after the header. Only those marker bytes change. Spaces, Unicode, CRLF and the last newline outside the marker are preserved. The generator is the only writer of SKILL.md. Keep the directory stable during execution. Use a separate destination for another writer. A host using an Instructions manifest can distribute the finished file while retaining its existing rule subscriptions. Running a second renderer on the same destination would make ownership ambiguous.

## Observable contract

| First matching condition | Authorized outcome |
|---|---|
| Disabled, unrequested, denied or invalid value | Skip |
| Missing grant or unavailable dependency | Defer this operation |
| Either limit or request says once | Run once, finish on empty |
| Both allow continuing work | Continue, rotate on empty without retrying the same delivery |

Scope and grant are independent. A caller must recover any prior restrictions before classifying a request. No receipt can change the ceiling. The first two columns take precedence over the other four. The six columns are representatives of the 108 combinations of three ceilings, three requests, three grants, two availability states and two result states. Each row reads just its own ceiling. The four independent ceilings have 81 possible combinations.

A successful generate or exact check exits 0. Check reports an absent or different SKILL.md as drift (1). Invalid invocation, invalid input, failed compilation or I/O error exits 2. Only generate can replace the destination. Resolve the reported cause and repeat with the same sources. Verification scratch files are separate from the skill. No stored proof or prior executable can authorize a new run.

## Evidence and limits

| Requirement | Producer and consumer | Evidence and remaining assumptions |
|---|---|---|
| [Decide](spec/catalog.json) | Policy author supplies the limits. The table generator uses the production Rust decision. | A prelude calls the actual function on all four keys. Verus must establish equality with all four claimed bytes. The host owns the action names and the facts. |
| Project | The renderer reads the validated limits and one template. An installer consumes the complete document. | Strict verification covers the real branch, cell selection, byte order and slot replacement. The Rust tests use a separate truth table and full document. Human interpretation of the labels still needs review. |
| Check | An installer compares to the same projection. The reviewer observes exit status and original bytes. | Rust doubles exercise I/O failure paths. The OS, file identity, Verus and compiler execution, UTF-8 decoding and atomic rename are trusted. The tool never contacts a task service. |

The proof root is [main.rs](crates/skills/src/main.rs). The selected compiler and invoked source, including I/O boundaries, must match the registered inputs. Command-line verification checks the host policy afresh. Any proof about the general generator applies only to its verified build. The author supplies trusted Rust, including any contracts or dependencies. Review these separately. A solver cannot establish real consent, prompt comprehension, correct host facts or service effects.

The algorithm visits four rows of six cells and scans bounded input bytes. Work outside compilation grows linearly with the document. Use three fresh renders and three repeat checks each at the smallest and largest supported input on the same machine. Record elapsed time, peak resident bytes and output length. Compare with an unchanged-output check. A missing or repeated slot, changed byte, interrupted write, unavailable compiler or invalid claim must preserve the previous skill. Keep recovery results separate from the first failure.

The existing Instructions renderer can assemble a manifest and install guides. It lacks the relationship between a Rust decision and an emitted cell. A parallel proof model would allow the real branch to change unnoticed. A remote evaluator introduces service availability and authority concerns. Revisit the fixed four operations when a real consumer needs more independent choices. Until then split unrelated actions across skills.

## Work on this repository

Run `mise trust`, then `mise run harness-setup`. Commit registered changes on a work branch and run `mise exec -- chrono-harness check`. See the [template instructions](.chrono-harness/TEMPLATE.md#rust-verus) for proof inputs and platform setup.
