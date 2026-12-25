# core-fix/long-words

Two small faults of the kit, one commit, on `platform2/core-fixes` 3b6c7207 (`git am -3`). Only `server/resources` and `docs/feature-map.toml` change; no Rust, no contract, no right.

| Fault | Cause | Now |
| --- | --- | --- |
| A `TitleField` ends in the middle of its fifth line: on a phone about 80 letters are to be seen, the rest scrolls inside. | `AutoTextarea` stops at 160 px, which is right for a message, not for a title. | A title is as high as its text. |
| A chosen word wider than a `MultiSelectField` pushes the field over the edge of the page (1,532 px on a phone of 375). | The grid around it takes the width of its content. | The field keeps its width, the word ends in "…" and is told whole on pointing at it. |

Proof: `e2e-plugins/wide.spec.ts`, red first for each of the two; 51 Playwright tests around it, 1450 vitest, tsc, eslint and `cargo xtask verify` are green. The gallery page `echo` of the showcase shows the heading once more as a choice for it.
