#!/bin/sh
# Builds the RPMs of this checkout: packaging/rpm.sh [<folder for the result>]
# It builds the commit HEAD: what is not committed is not in it.
# The default folder is build/rpm. The binary RPM is under RPMS/noarch/, the source RPM under SRPMS/.
# Needs: rpm-build git-core tar gzip findutils
# A build asks nothing of the network.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
if ! git -C "$here" rev-parse --git-dir >/dev/null 2>&1; then
  echo "rpm.sh needs a git checkout: $here is not one" >&2
  exit 2
fi
out=${1:-$here/build/rpm}
mkdir -p "$out/SOURCES"
out=$(cd "$out" && pwd)

# The build is of the commit HEAD, never of the working tree: the spec and the files come from it.
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
if [ -n "$(git -C "$here" status --porcelain --untracked-files=normal)" ]; then
  echo "rpm.sh: the checkout has changes that are not committed; they are not in the build" >&2
fi
git -C "$here" show HEAD:packaging/watchbill-adapters.spec >"$tmp/watchbill-adapters.spec"

# The version is in one place: the spec.
version=$(sed -n 's/^Version:[[:space:]]*\([^[:space:]]*\)$/\1/p' "$tmp/watchbill-adapters.spec")

# The date of the package is the date of the commit, so two builds of one commit agree.
SOURCE_DATE_EPOCH=$(git -C "$here" log -1 --format=%ct)
export SOURCE_DATE_EPOCH

echo "rpm.sh: packing $(git -C "$here" rev-parse HEAD) into $out/SOURCES/watchbill-adapters-$version.tar.gz" >&2
git -C "$here" archive --format=tar.gz --prefix="watchbill-adapters-$version/" \
  -o "$out/SOURCES/watchbill-adapters-$version.tar.gz" HEAD

echo "rpm.sh: the build starts: rpmbuild -ba packaging/watchbill-adapters.spec" >&2
rpmbuild -ba "$tmp/watchbill-adapters.spec" --define "_topdir $out" \
  --define "use_source_date_epoch_as_buildtime 1" --define "clamp_mtime_to_source_date_epoch 1" \
  --define "source_date_epoch_from_changelog 0"
find "$out/RPMS" "$out/SRPMS" -name '*.rpm'
