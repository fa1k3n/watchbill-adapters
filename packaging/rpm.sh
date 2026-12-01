#!/bin/sh
# Builds the RPMs of this checkout: packaging/rpm.sh [<folder for the result>]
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

# The version is in one place: the spec.
version=$(sed -n 's/^Version:[[:space:]]*\([^[:space:]]*\)$/\1/p' "$here/packaging/watchbill-adapters.spec")

# The date of the package is the date of the commit, so two builds of one commit agree.
SOURCE_DATE_EPOCH=$(git -C "$here" log -1 --format=%ct)
export SOURCE_DATE_EPOCH

# The files git knows or would take, so no build output goes into the package. Folders that hold a
# repository of their own are listed by git with a trailing /, and left out.
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(cd "$here" && git ls-files -co --exclude-standard -z) | grep -zv '/$' >"$tmp/files" || true
echo "rpm.sh: packing $here into $out/SOURCES/watchbill-adapters-$version.tar.gz" >&2
(cd "$here" &&
  tar --null -T - --sort=name --mtime="@$SOURCE_DATE_EPOCH" --owner=0 --group=0 --numeric-owner \
    --transform "s,^,watchbill-adapters-$version/," -czf "$out/SOURCES/watchbill-adapters-$version.tar.gz") <"$tmp/files"

echo "rpm.sh: the build starts: rpmbuild -ba packaging/watchbill-adapters.spec" >&2
rpmbuild -ba "$here/packaging/watchbill-adapters.spec" --define "_topdir $out" \
  --define "use_source_date_epoch_as_buildtime 1" --define "clamp_mtime_to_source_date_epoch 1" \
  --define "source_date_epoch_from_changelog 0"
find "$out/RPMS" "$out/SRPMS" -name '*.rpm'
