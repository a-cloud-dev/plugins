# Design acceptance and Figma compatibility

Run with Chromium and a resolvable Playwright package:

    python3 plugins/design/tools/bundle.py
    node --test --test-concurrency=1 plugins/design/tests/editor.mjs plugins/design/tests/workflow.mjs plugins/design/tests/figma-real.mjs

Set PLAYWRIGHT_MODULE to an absolute Playwright ESM module path if it isn't
installed beside the checkout; set E2E_CHROMIUM to use an existing executable.
The tests boot checksum-pinned FigCraft v0.21.0 in Chromium/SwiftShader with the
same restrictive CSP and opaque iframe sandbox as offline Drive Design.
They exercise editor behavior with FigCraft controls and a real pointer click.
The surrounding Drive persistence transport is a controlled postMessage host;
these tests do not attest production storage, ACLs, or live collaboration.

| Workflow | Acceptance check |
| --- | --- |
| Native design | Author top-level frames with nested vertical/horizontal auto layout and assert effective geometry and spacing. |
| Variables | Bind a number variable to a layer's width, change it from 100 to 172, assert geometry and binding before and after reload. |
| Components | Create a component and variant; switch the instance and verify the actual linked main, including after reload. |
| Vectors | Create a three-vertex path, resize the editable layer and export a real SVG path; verify retained after reload. |
| Prototype | Author a navigation link, export self-contained HTML, reload native bytes and click the real in-editor hotspot; assert destination and back stack. |
| Static export | Decode actual PNG bytes and check signature and image width; check SVG path markup. |
| Figma-origin binary | Import MIT Feather Figma library (two pages, 1,082 layers), assert editable icon component, reopen edited copy, and check original bytes unchanged. |
| Import limitations | Four Feather vector nodes open empty with a warning. A genuine Figma export is tested, but not every Figma version, real-world component library, shared dependencies, text/font parity, FigJam, Figma Sites, Figma plugin runtimes, or Figma writeback. |
| REST design JSON | Previously tested with a handcrafted CLI fixture; not a Drive-open route in this harness. |
| Sharing and collaboration | Not covered by these offline design tests; separate host integration required. |

The .fig route is import-as-copy, not Figma export or round-trip compatibility.
Do not infer fidelity from a clean import: the synthetic Northstar CLI round trip
can gain an implicit node while reporting no warning.
