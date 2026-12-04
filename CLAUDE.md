# Working rules

The package `watchbill-adapters`: the adapters of `wb`, the command of watchbill.
What it is, and how it is installed, is in [README.md](README.md).

Where this file says nothing else, the rules of fa1k3n/watchbill hold: its `CLAUDE.md`, and the practice in its `docs/working.md`.
An issue of this repository is `#<n>`.
An issue of `wb` is `fa1k3n/watchbill#<n>`.
The rules below that restate watchbill's are a summary: the rest of watchbill's still hold.

## The repository

- Only general material.
  Never a client's tool, host or data, in files, tests or recorded answers.
- It stands alone.
  It names no project other than watchbill and watchbill-vscode.
- Documents are short, plain sentences, British spelling (organisation, licence).
- A change that adds, moves or removes a file of the code changes `docs/architecture/adapters.c4` in the same pull request.
  The test `conformance/tests/architecture.rs` says what the code is.

## The work

- Each piece of work is an issue, and the issue is the spec.
  Build what it says, and write any deviation into the issue before or with the change.
- An issue is written in the form of [.github/ISSUE_TEMPLATE/piece.md](.github/ISSUE_TEMPLATE/piece.md): the problem, the suggestion, goals, done when, not in this issue, decisions.
- Tests first.
  Every new test is red before the change that makes it pass.
- A change reaches `main` only through a pull request, from a branch `issue-<number>-<words>`.
  Documents too.
- The review is a fresh session, one model level above the one that built the change.
  It starts from the issue and the diff, never from the author's summary.
  It writes one comment whose first line starts with `[review]`.
  A piece built at the top level is reviewed by the owner.
- The pull request is a draft while the review goes on.
  The author answers every finding in one `[answer]` comment, and the reviewer takes a second look.
  Then the session that runs the piece marks it ready, with one `[ready]` comment.
  A push after that comment puts the pull request back to draft until it has been looked at again.
- The session that wrote a change never merges it.
  The owner merges, with a squash.
- Stage files by name, never all at once.

## The package

- **An RPM, `noarch`,** from `packaging/watchbill-adapters.spec`.
  It installs every file `adapters/*.yml` into `/usr/share/watchbill/adapters/`, and may hold none.
- **It requires the interface, not a range of `wb`:** `watchbill-adapter-interface >= 1.0` and `< 2`, and `jq`.
- **The version is in the spec alone.**
  A release tag is `<digits>.<digits>.<digits>`, annotated, on `main`, and must be that version (`packaging/check-tag.sh`).
- **A build is of a commit,** never of the working tree.
  `adapters` must be a real folder, and anything under it that is not a regular file named `*.yml`, or is hidden, stops the build.
- **Built and signed by CI, never by hand.**
  Every RPM is built by `.github/workflows/build.yml`: unsigned for a pull request, signed for the nightly build and the release.
  The key is the secret `RPM_SIGNING_KEY` of the environment `signing`, which the owner allows only for `main` and release tags.
  Its public key is `packaging/RPM-GPG-KEY-watchbill-adapters`.
  `packaging/sign.sh` signs nothing with any other key.
- **A build asks nothing of the network** beyond the distribution's repositories.
- **The tests of the package** are under `packaging/test/`, and run on Fedora and on Enterprise Linux 9.
  `test-install.sh` installs packages, so it runs only as root in a container.
  Until fa1k3n/watchbill#188 is released, it shows the interface with a stand-in, `packaging/test/standin.spec`.

## The line with `wb`

- **The interface is `wb`'s,** in `docs/adapters.md` of fa1k3n/watchbill (fa1k3n/watchbill#476).
  It says each kind's operations, what `wb` gives each, and what each answers.
  An adapter adds no operation of its own.
  Anything new in the interface is decided in `wb` first, by the owner.
- **An adapter names what it implements,** in `implements:`.
  `interface:` is major.minor in quotes (`"1.0"`), the lowest it needs.
  `kinds:` is a list.
  Each kind it names is implemented whole: every operation the interface has for it, and no operation of a kind it does not name.
  `wb` refuses a file that misses one.
- **Each operation is a list of words with no shell.**
  A tool's answer is turned into `wb`'s word by `result`, a `jq` program.
  Its failures are turned into `wb`'s error words by `errors`.
- **An adapter decides nothing,** and lifts no limit of a role.
  It only carries words between `wb` and a tool.
  What may run, and where, is decided by `wb` and the organisation.
- **The adapters of this package have names without `/`.**
  A name with `/` is an organisation's or a team's.
- **Never edited where installed.**
  `wb` holds every file of the package to the digest RPM recorded, and refuses one that differs.
  A fix is a release.
- **Each kind has a conformance suite** in this repository.
  An adapter is run against recorded answers of its tool, and must give `wb`'s words.
  An adapter is taken when it passes the suites of every kind it names.
  The suites and their runner are the crate `conformance/`, and the recordings are in `conformance/recordings/`.
  The calls of a recording are recorded from the tool by a script.
  The `cases:` and `cannot:` tables are written to match them.
  `cases:` names the input of each case.
  A recording may list in `cannot:` the error-word cases its tool cannot give.
  Each has a reason.
  `conform` skips these cases and counts them.
  The error words skipped for a tool are not tested for it.
  `conform` runs them on every `adapters/*.yml` of the checkout, and `cargo test` in `conformance/` tests the runner.
