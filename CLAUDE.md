# Plugins of a.cloud

The rules of [a.cloud](https://github.com/a-cloud-dev/a.cloud/blob/main/CLAUDE.md) hold here too. They are enforced by its checker, not by this file. If a correction is needed twice, a check is added there.

```bash
cargo run -q --manifest-path ../a.cloud/Cargo.toml -p xtask -- verify --rules plugin --root plugins/<id>
```

| Rule | In a plugin | Checked by |
| --- | --- | --- |
| No code comments | Make the code say it, or fix the cause | `comments` for Rust, review for the rest |
| Small files and functions | Rust 400 lines, TypeScript, CSS and scripts 300, functions 60 | `size`, clippy |
| Nothing silenced, nothing unfinished | No `#[allow]`, `todo!`, `unwrap`, `expect` or `panic!` outside tests. Helpers of tests that look unused belong into one test program: `tests/suite.rs` with a `mod` for each file | `escape-hatches`, clippy |
| The lints of a.cloud | The same `[lints.clippy]` and `clippy.toml` | `setup` |
| No secrets, no leftovers | | `secrets`, `hygiene` |
| One look | Pages are made of the elements of the cloud. A `Surface` uses its colours, letters and radii, at most 8 px, and draws itself only what no element can | `radius`, review |
| SQL in one place | In the modules that own a table, never in pages, calls or jobs | review |
| Real tests | Against a real PostgreSQL, no mocks of our own code | review |
| Every function is proven | In `SCORECARD.md`, with the test or measurement | `setup`, review |
| Framework first | What the SDK can do is used: rights, search, events, files, jobs, elements. What is missing goes to `CORE-REQUESTS.md`, never around it | review |
| Only test data | Generated or publicly licensed, with its source. Never personal files of anybody | review |
| Own folder only | `plugins/<id>`. Other plugins are reached through exported interfaces, never through their tables | lead session |

Commits follow `type: description`. No GitHub Actions are started from here.

## Icons

`assets/icon.svg` of every plugin looks like one family: `viewBox="0 0 64 64"`, the tile `<rect x="2" y="2" width="60" height="60" rx="17" fill="#E8F0FF"/>`, on it one figure of about 40 units made of flat, round shapes in `#1855EE`, `#427BFA`, `#6999FF`, `#B5CDFF` and `#E8F0FF`. No text, no gradient, no shadow, readable at 28 pixels. Only `office` has colours of its own, for its three programs.
