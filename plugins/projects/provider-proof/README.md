# Projects-owned provider proof

This independent component builds actual Rust bindings from the Projects
[read contract](../contracts/projects-read.wit). Its only export is the
Projects lookup, with a record produced by Projects-owned Rust code. The
provider world here belongs to the proof, not to the public contract.

The proof **requires an explicit synthetic fixture at build time** via
`ACLOUD_PROJECTS_PROOF_FIXTURE`, using absolute path to a TSV file of key,
summary and resolved boolean. It has no read access to a host filesystem,
network, database or production workspace. A missing key returns the
contract's `not-found` variant. The fixture has no identity or permission
system: it does not implement `denied` and is not a production provider.

Run `sh plugins/projects/provider-proof/smoke.sh` from the plugin repository.
It requires Rust with target `wasm32-unknown-unknown`, wasm-tools
1.254.2 and Wasmtime 48.0.12. Override the tool executables with absolute
paths via `WASM_TOOLS` and `WASMTIME`; set `CARGO_TARGET_DIR` to an absolute
scratch output directory to reuse compiled dependencies. The smoke check
validates zero component imports and directly calls the exact versioned
export for one successful record and one missing key.

No published manifest, registry entry, or native Projects deployment uses
this fixture. The existing native SQL and membership checks remain in place.
A deployable provider still needs approved generic platform services, tenant
isolation, permission checks, and parity with that native behavior.
