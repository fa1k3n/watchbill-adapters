# watchbill-adapters

The adapters of `wb`, the command of watchbill.
An adapter tells `wb` how to work with one outside tool: a tracker, a git server, a CI.
It is one YAML file to a tool, which `wb` reads and runs.
The adapters are files, not a library loaded into `wb`.

The package is an RPM of its own, beside `watchbill`.
A new adapter, or a fix to one, needs no release of `wb`.

## What it gives

Each adapter names the kinds it implements.
The first kinds are these:

- `tracker`: the text and the address of an issue.
- `change`: the text and the address of a change, the change of a branch, and a draft change opened from a branch.
- `ci`: whether the checks of a change are `green`, `red` or `pending`.

The interface of each kind is `wb`'s, in `docs/adapters.md` of fa1k3n/watchbill (fa1k3n/watchbill#476).
This package implements it and adds nothing to it.

The adapters are these:

- `github`: the tool `gh`, for the kinds `tracker`, `change` and `ci`.
- `gitlab`: the tool `glab`, for the kinds `tracker`, `change` and `ci`.

The `ci` kind answers `green`, `red` or `pending` for the checks of a change.
`github` reads the bucket of each check of `gh pr checks`.
`pass` and `skipping` are `green`.
`fail` and `cancel` are `red`.
Any other bucket, and no check at all, is `pending`.
`gitlab` reads the status of the head pipeline of the merge request.
`success` and `skipped` are `green`.
`failed` and `canceled` are `red`.
Every other status is `pending`: `manual`, `scheduled`, `running`, and no pipeline yet.
A person runs a manual job, so it is not `green`.

## Architecture

The model of the architecture is in `docs/architecture/`, in LikeC4.
A test in `conformance/` holds it to the code: each file of the code is named by one component.

## What it needs

The package needs `watchbill-adapter-interface` 1.x, which `wb`'s RPM provides.
`dnf` refuses to install it beside a `wb` that does not provide that interface.
It needs `jq` too, which runs the step that turns a tool's answer into `wb`'s word.

Each adapter also names the tools it calls.
`wb doctor` says whether each is there.
Each adapter says how a person signs in to each tool.
Where it can, it also says how to ask whether they are signed in, in `signed_in`, which a tool may leave out.
`wb doctor` asks it only when told to by a flag that names it, as it uses the network.
The `signed_in` of `gh` and of `glab` answers `unreachable` where the tool says the host was not reached.
A refused certificate and the timeouts the adapters list are `unreachable` too, in `signed_in` and in every operation.
In `signed_in`, any other exit 1 is `not_signed_in`.
Only a refused proxy is recorded as not reached.
`wb` shows how to sign in and never runs it.
The `gitlab` adapter asks `watchbill.yml` for the value `host`, the host that `glab` is asked about.

## Installing

```sh
dnf install watchbill-adapters
```

It is installed beside `watchbill`, into `/usr/share/watchbill/adapters/`.
`wb` holds each file there to the digest the RPM recorded, and refuses one that differs.
A team names the adapter it uses in its `watchbill.yml`, with the values the adapter asks for.

Without this package, `wb` still works.
A team takes jobs in as text, or uses adapters of its own ([below](#adding-an-adapter-of-your-own)).

Each release on GitHub holds the RPMs, their `SHA256SUMS`, and the public key they are signed with.
Check them before you install.
The key must be the one in this repository, `packaging/RPM-GPG-KEY-watchbill-adapters`: compare the fingerprint `gpg` shows with that file's, not with the release's copy alone.
Its fingerprint is `D3C6 4483 1130 15C0 6B6F  5C7F 331D 5BA0 E9DD AE02`.

```sh
sha256sum -c --ignore-missing SHA256SUMS
gpg --show-keys RPM-GPG-KEY-watchbill-adapters
rpm --import RPM-GPG-KEY-watchbill-adapters
rpm -K watchbill-adapters-*.rpm
```

## Building

`packaging/rpm.sh` builds the RPMs of a checkout into `build/rpm/`.
It needs `rpm-build`, `git-core`, `tar`, `gzip` and `findutils`, and asks nothing of the network.
The tests of the package are under `packaging/test/`.
The RPMs that are released are built and signed by CI, never by hand.

The conformance suites of the kinds are in `conformance/`, with their runner, the command `conform`.
It runs each adapter against recorded answers of its tool, and needs `cargo`, `rust`, `rust-yaml-rust2-devel` and `jq`.
Run `cargo test` in `conformance/`, then `conformance/target/debug/conform` at the top of the checkout.
A recording may name, in `cannot:`, the error-word cases its tool cannot give.
Each has a reason.
`conform` skips these cases and counts them.
The error words skipped for a tool are not tested for it.
Each tool with a `signed_in` has three more cases: `signed_in`, `not_signed_in` and `unreachable`.
They are run from the recording signed in, signed out, and with a host that cannot be reached.
A call of a recording may name the `case` it answers, for these three cases alone, where the same words are run for each.
Any other name is refused.
The suite also checks that each tool with recorded calls has `sign_in`.

## Adding an adapter of your own

An organisation or a team may add an adapter for a tool of its own, in one of two places:

- `/etc/watchbill/adapters/`: the organisation's, written by its administrator.
- `.watchbill/adapters/` of the repository: the team's, read from the tip of the default branch.

Its name is `<namespace>/<name>`, with one `/`, the namespace chosen by the organisation or the team (`myteam/tracker`).
The adapters of this package have names without `/`, and only they may.
An adapter of your own is written in the same form as the package's, to the same interface.

## Licence

The Apache License, Version 2.0, in [LICENSE](LICENSE).
