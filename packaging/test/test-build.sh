#!/bin/sh
# The tests of the build: packaging/test/test-build.sh
# Builds the RPM of copies of this checkout: as it is, with no adapter, and with an example adapter
# added to those it ships, and checks what the package holds and what it requires.
# Needs: rpm-build git-core tar gzip findutils
# Exit 0 when every test passes, 1 when one fails.
set -eu

here=$(cd "$(dirname "$0")/../.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failed=0
ok() { echo "ok $1"; }
fail() { echo "FAILED $1: $2" >&2; failed=1; }

# A copy of the files git knows or would take, committed in a repository of its own, so the test
# builds the work as it is and never changes the checkout.
copy() {
  mkdir -p "$1"
  (cd "$here" && git ls-files -co --exclude-standard -z | tar --null -T - -cf -) | tar -xf - -C "$1"
  git -C "$1" init -q
  git -C "$1" add -A
  git -C "$1" -c user.name=test -c user.email=test@invalid commit -q -m copy
}

# Takes every adapter out of the copy in $1, and commits that, whatever the checkout ships.
no_adapters() {
  git -C "$1" rm -r -q adapters
  git -C "$1" -c user.name=test -c user.email=test@invalid commit -q -m no-adapters
}

# Builds the copy in $1 into $1.out, and prints the path of its binary RPM.
build() {
  if ! sh "$1/packaging/rpm.sh" "$1.out" >"$1.log" 2>&1; then
    tail -n 20 "$1.log" >&2
    return 1
  fi
  find "$1.out/RPMS" -name 'watchbill-adapters-[0-9]*.noarch.rpm'
}

copy "$tmp/plain"
no_adapters "$tmp/plain"
copy "$tmp/real"
copy "$tmp/example"
mkdir -p "$tmp/example/adapters"
printf 'name: example\n' >"$tmp/example/adapters/example.yml"
git -C "$tmp/example" add adapters/example.yml
git -C "$tmp/example" -c user.name=test -c user.email=test@invalid commit -q -m example

if ! plain=$(build "$tmp/plain") || [ -z "$plain" ]; then
  fail test_build_plain "the RPM of the checkout was not built"
  exit 1
fi
if ! real=$(build "$tmp/real") || [ -z "$real" ]; then
  fail test_build_real "the RPM of the checkout as it is was not built"
  exit 1
fi
if ! example=$(build "$tmp/example") || [ -z "$example" ]; then
  fail test_build_example "the RPM with an example adapter was not built"
  exit 1
fi

# The package holds no code: one RPM for every machine.
if [ "$(rpm -qp --qf '%{ARCH}' "$plain")" = noarch ]; then
  ok test_build_noarch
else
  fail test_build_noarch "the RPM is not noarch"
fi

# With no adapter in the checkout, the package still owns the folder of the adapters, and holds no adapter.
files=$(rpm -qp --qf '[%{FILEMODES:perms} %{FILENAMES}\n]' "$plain")
if echo "$files" | grep -qx 'drwxr-xr-x /usr/share/watchbill/adapters' &&
  ! echo "$files" | grep -q '^-.* /usr/share/watchbill/adapters/'; then
  ok test_build_with_no_adapter
else
  fail test_build_with_no_adapter "the folder of the adapters is not owned, or holds a file: $files"
fi

# The adapter this repository ships is in the package of the checkout as it is.
if rpm -qp --qf '[%{FILEMODES:perms} %{FILEUSERNAME} %{FILENAMES}\n]' "$real" |
  grep -qx -- '-rw-r--r-- root /usr/share/watchbill/adapters/github.yml'; then
  ok test_build_installs_github
else
  fail test_build_installs_github "github.yml is not installed as 0644 root in the RPM of the checkout"
fi

if rpm -qp --qf '[%{FILEMODES:perms} %{FILEUSERNAME} %{FILENAMES}\n]' "$real" |
  grep -qx -- '-rw-r--r-- root /usr/share/watchbill/adapters/gitlab.yml'; then
  ok test_build_installs_gitlab
else
  fail test_build_installs_gitlab "gitlab.yml is not installed as 0644 root in the RPM of the checkout"
fi

# An adapter of adapters/ is installed under /usr/share/watchbill/adapters/, read-only to all but root.
files=$(rpm -qp --qf '[%{FILEMODES:perms} %{FILEUSERNAME} %{FILENAMES}\n]' "$example")
if echo "$files" | grep -qx -- '-rw-r--r-- root /usr/share/watchbill/adapters/example.yml'; then
  ok test_build_installs_adapter
else
  fail test_build_installs_adapter "example.yml is not installed as 0644 root: $files"
fi

# Nothing is installed outside the folder of the adapters but the licence and the README.
outside=$(echo "$files" | awk '{print $3}' | grep -v \
  -e '^/usr/share/watchbill$' -e '^/usr/share/watchbill/adapters$' -e '^/usr/share/watchbill/adapters/' \
  -e '^/usr/share/licenses/watchbill-adapters' -e '^/usr/share/doc/watchbill-adapters' || true)
if [ -z "$outside" ]; then
  ok test_build_nothing_else
else
  fail test_build_nothing_else "files outside the folder of the adapters: $outside"
fi

# The package requires the interface 1.x that wb's RPM provides, and jq; no range of wb.
requires=$(rpm -qp --requires "$plain")
if echo "$requires" | grep -qx 'watchbill-adapter-interface >= 1.0' &&
  echo "$requires" | grep -qx 'watchbill-adapter-interface < 2' &&
  echo "$requires" | grep -qx 'jq' &&
  ! echo "$requires" | grep -q '^watchbill\( \|$\)'; then
  ok test_build_requires_interface
else
  fail test_build_requires_interface "the requirements are not the interface 1.x and jq: $requires"
fi

# A file of adapters/ that is not *.yml is not left out without a word: the build fails, naming it.
copy "$tmp/other"
mkdir -p "$tmp/other/adapters"
printf 'name: other\n' >"$tmp/other/adapters/other.yaml"
git -C "$tmp/other" add adapters/other.yaml
git -C "$tmp/other" -c user.name=test -c user.email=test@invalid commit -q -m other
if ! build "$tmp/other" >/dev/null 2>&1 && grep -q 'adapters/other.yaml' "$tmp/other.log"; then
  ok test_build_refuses_other_file
else
  fail test_build_refuses_other_file "a build with adapters/other.yaml did not fail naming it"
fi

# A hidden file is not left out without a word either: the build fails, naming it.
copy "$tmp/hidden"
mkdir -p "$tmp/hidden/adapters"
printf 'name: hidden\n' >"$tmp/hidden/adapters/.hidden.yml"
git -C "$tmp/hidden" add adapters/.hidden.yml
git -C "$tmp/hidden" -c user.name=test -c user.email=test@invalid commit -q -m hidden
if ! build "$tmp/hidden" >/dev/null 2>&1 && grep -q '^adapters/ holds what is not adapters/\*\.yml: .*adapters/\.hidden\.yml' "$tmp/hidden.log"; then
  ok test_build_refuses_hidden_file
else
  fail test_build_refuses_hidden_file "a build with adapters/.hidden.yml did not fail naming it"
fi

# A symlink named *.yml is not an adapter: install would follow it and put a file of the build
# machine into the RPM. The build fails, naming it.
copy "$tmp/link"
mkdir -p "$tmp/link/adapters"
ln -s /etc/passwd "$tmp/link/adapters/link.yml"
git -C "$tmp/link" add adapters/link.yml
git -C "$tmp/link" -c user.name=test -c user.email=test@invalid commit -q -m link
if ! build "$tmp/link" >/dev/null 2>&1 && grep -q '^adapters/ holds what is not adapters/\*\.yml: .*adapters/link\.yml' "$tmp/link.log"; then
  ok test_build_refuses_symlink
else
  fail test_build_refuses_symlink "a build with the symlink adapters/link.yml did not fail naming it"
fi

# `adapters` itself must be a real folder. A symlink to a folder is not followed into the RPM, and a
# file of that name is not an empty folder: the build fails, saying so.
copy "$tmp/dirlink"
no_adapters "$tmp/dirlink"
mkdir -p "$tmp/dirlink/elsewhere"
printf 'name: elsewhere\n' >"$tmp/dirlink/elsewhere/elsewhere.yml"
ln -s elsewhere "$tmp/dirlink/adapters"
git -C "$tmp/dirlink" add adapters elsewhere
git -C "$tmp/dirlink" -c user.name=test -c user.email=test@invalid commit -q -m dirlink
if ! build "$tmp/dirlink" >/dev/null 2>&1 && grep -q '^adapters is not a real folder' "$tmp/dirlink.log"; then
  ok test_build_refuses_adapters_symlink
else
  fail test_build_refuses_adapters_symlink "a build with adapters as a symlink to a folder did not fail saying so"
fi
copy "$tmp/dirfile"
no_adapters "$tmp/dirfile"
printf 'name: file\n' >"$tmp/dirfile/adapters"
git -C "$tmp/dirfile" add adapters
git -C "$tmp/dirfile" -c user.name=test -c user.email=test@invalid commit -q -m dirfile
if ! build "$tmp/dirfile" >/dev/null 2>&1 && grep -q '^adapters is not a real folder' "$tmp/dirfile.log"; then
  ok test_build_refuses_adapters_file
else
  fail test_build_refuses_adapters_file "a build with adapters as a file did not fail saying so"
fi

# The build is of the commit: a file that is not committed is not in it.
copy "$tmp/stray"
mkdir -p "$tmp/stray/adapters"
printf 'name: stray\n' >"$tmp/stray/adapters/stray.yml"
if stray=$(build "$tmp/stray") && [ -n "$stray" ] &&
  ! rpm -qlp "$stray" | grep -q 'adapters/stray.yml'; then
  ok test_build_is_the_commit
else
  fail test_build_is_the_commit "a file not committed is in the RPM, or it was not built"
fi

exit "$failed"
