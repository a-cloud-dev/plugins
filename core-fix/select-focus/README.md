# core-fix/select-focus

One small fault of the kit, one commit, on `platform2/core-fixes` 335dd949 (`git am -3`). Only `server/resources` and `docs/feature-map.toml` change; no Rust, no contract, no right.

| Fault | Cause | Now |
| --- | --- | --- |
| After a choice or Escape in a compact `Select`, or one in a `Property`, the keyboard is on the body: whoever has no mouse starts at the top of the page again. | The `Select` opens its menu with `restoreFocus={false}`. | The line is gone. The menu gives the keyboard to the button only when nothing else took it, so a choice that sends it elsewhere, as in the bar of an editor, still does. |

Proof: `server/resources/js/ui/kit/Select.dom.test.tsx`, red first for the choice and for Escape; 1474 vitest, 122 Playwright tests of the pages of apps in Chromium, tsc, eslint and `cargo xtask verify` are green. Not tried in Firefox and WebKit.
