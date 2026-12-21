# Drive-owned WIT (experimental)

This is the plugin-owned browse and bounded-read proposal, not a released
capability or an active provider. Consumers import only what they need.
The host supplies authenticated invocation context; callers cannot select an
actor, and opaque references are not permission tokens. The provider rechecks
scope and current authorization before revealing metadata or opening bytes.
An inaccessible target and a missing target both resolve to `not-visible`
where reporting a distinction would reveal existence.

A read requires a nonzero bounded byte window and the exact visible revision.
The stream remains bound to that revision and invocation; revoke, cancel or
expire the invocation and the provider must stop serving it. Temporary empty
reads are not EOF. Cursors must be opaque and bound to caller, tenant, policy
epoch and folder; they never confer access. No writing, sharing, search or
root discovery is part of this proposal.

## Type check

Use wasm-tools 1.254.2 and the official
[WASI IO 0.2.8 WIT](https://github.com/WebAssembly/wasi-io/tree/3983fe1feab6b3a3b4e5c47c8b13daaf22266f00/wit):

    ./plugins/drive/contracts/verify.sh /path/to/wasi-io/wit

The script checks the exact two consumer import surfaces after binary encoding.
This is a type proof only. Runtime admission, ACL changes while streaming,
storage integration and revision/visibility tests remain prerequisites.
