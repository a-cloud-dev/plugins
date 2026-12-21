# Projects extension contracts

Projects owns its business interfaces and UI extension points in this directory.
They are **experimental source contracts**, not new installable artifacts, and
do not change either existing Projects package version. Consumers should pin
the source revision and exact contract version. The contract history is in
[CHANGELOG.md](CHANGELOG.md).

## Issue summary lookup

[projects-read.wit](projects-read.wit) defines
`acloud:projects-read/lookup@0.2.0`. It accepts a human-readable issue key;
the result contains the canonical key, title and resolved status only. The
implementation is [Projects::issue_summary](../src/domain/issue_read.rs).
It evaluates current project membership and IAM with the authenticated end
user, not an account identifier supplied by a guest. Missing issues and
missing project membership are not distinguished. A platform or provider
policy refusal maps to `denied`; internal failures are host errors rather
than additional contract data. The app and calling workload still require
separate zone and permission checks before the call. A native test covers
member and nonmember lookup plus membership revocation.

The [independent component proof](../provider-proof/README.md) compiles
this export using synthetic data. This package does not publish the host's
benchmark world or register a production provider. An app-independent host must resolve the exact approved
provider binding and carry the authenticated workload, user and tenant context.
The provider is responsible for current domain authorization. First-party and
third-party consumers must import this same contract via the same public SDK.
That is a release gate, not implemented distribution support.

## Issue sidebar

[extension-points.toml](extension-points.toml) describes the
`projects.issue.sidebar` contribution surface rendered in
[IssuePanel](../src/features/ui/IssuePanel.tsx). Version `0.1.0` describes
the current context keys only; the existing renderer still discovers this
surface by ID, not by version. The values describe an existing authorized
issue view, are not credentials, and grant no permission to fetch or edit it.
The numeric issue identifier follows the existing frontend payload, not the
WIT issue-key lookup. Do not treat either extension-point admission or
version negotiation as deployed just because the declaration validates.
