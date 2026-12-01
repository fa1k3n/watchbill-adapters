#!/bin/sh
# Signs RPMs: packaging/sign.sh <public key file> <rpm>...
# The secret key is read from the environment, RPM_SIGNING_KEY: armoured, with no passphrase.
# It must be the key of the public key file, or nothing is signed. In CI the file is
# packaging/RPM-GPG-KEY-watchbill-adapters and the key is the repository's secret of that name.
# Every RPM is then checked against the public key alone, in an rpm database of its own.
# Needs: rpm-sign gnupg2
# Exit 0 when every RPM is signed and holds, 1 when it is refused, 2 when it is used wrongly.
set -eu

if [ $# -lt 2 ]; then
  echo "usage: sign.sh <public key file> <rpm>..." >&2
  exit 2
fi
pub=$1
shift
if [ ! -f "$pub" ]; then
  echo "sign.sh: the public key $pub is not there; nothing is signed" >&2
  exit 1
fi
if [ -z "${RPM_SIGNING_KEY:-}" ]; then
  echo "sign.sh: RPM_SIGNING_KEY is not set; nothing is signed" >&2
  exit 1
fi
for rpm in "$@"; do
  if [ ! -f "$rpm" ]; then
    echo "sign.sh: $rpm is not there; nothing is signed" >&2
    exit 1
  fi
done

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
GNUPGHOME=$tmp/gnupg
export GNUPGHOME
mkdir -m 0700 "$GNUPGHOME"

printf '%s\n' "$RPM_SIGNING_KEY" | gpg --batch --quiet --import 2>"$tmp/import.log" || {
  echo "sign.sh: RPM_SIGNING_KEY is not a key gpg can import; nothing is signed" >&2
  exit 1
}
secret=$(gpg --batch --with-colons --list-secret-keys | awk -F: '$1 == "fpr" { print $10; exit }')
public=$(gpg --batch --with-colons --show-keys "$pub" | awk -F: '$1 == "fpr" { print $10; exit }')
if [ -z "$secret" ] || [ "$secret" != "$public" ]; then
  echo "sign.sh: RPM_SIGNING_KEY (${secret:-no secret key}) is not the key of $pub (${public:-none}); nothing is signed" >&2
  exit 1
fi

rpmsign --define "_gpg_name $secret" --addsign "$@" >"$tmp/sign.log" 2>&1 || {
  cat "$tmp/sign.log" >&2
  echo "sign.sh: rpmsign failed" >&2
  exit 1
}

mkdir "$tmp/db"
rpm --dbpath "$tmp/db" --import "$pub"
for rpm in "$@"; do
  if ! rpm --dbpath "$tmp/db" -K "$rpm" 2>&1 | grep -q 'signatures OK'; then
    echo "sign.sh: $rpm does not hold for $pub after signing" >&2
    exit 1
  fi
done
echo "sign.sh: signed with $secret: $*" >&2
