#!/bin/sh
# Checks a release tag: packaging/check-tag.sh <tag> [<folder of the checkout>]
# The tag must be of the form <digits>.<digits>.<digits> and be the version of the spec. When the
# checkout holds a tag of that name, it must be annotated: its message is the release's notes.
# Exit 0 when it holds, 1 when it does not, 2 when it is used wrongly.
set -eu

if [ $# -lt 1 ] || [ $# -gt 2 ]; then
  echo "usage: check-tag.sh <tag> [<folder of the checkout>]" >&2
  exit 2
fi
tag=$1
here=${2:-$(cd "$(dirname "$0")/.." && pwd)}

form="check-tag: the tag '$tag' is not of the form <digits>.<digits>.<digits>"
case $tag in
  *[!0-9.]* | .* | *. | *..* | '') echo "$form" >&2; exit 1 ;;
esac
if [ "$(printf '%s' "$tag" | tr -cd '.' | wc -c | tr -d ' ')" != 2 ]; then
  echo "$form" >&2
  exit 1
fi

version=$(sed -n 's/^Version:[[:space:]]*\([^[:space:]]*\)$/\1/p' "$here/packaging/watchbill-adapters.spec")
if [ "$tag" != "$version" ]; then
  echo "check-tag: the tag is $tag but the version of the spec is $version" >&2
  exit 1
fi
if git -C "$here" rev-parse -q --verify "refs/tags/$tag" >/dev/null 2>&1 &&
  [ "$(git -C "$here" cat-file -t "refs/tags/$tag")" != tag ]; then
  echo "check-tag: the tag $tag is not annotated; a tag is annotated, with the release's notes in its message" >&2
  exit 1
fi
echo "check-tag: $tag is the version of the spec" >&2
