#!/bin/sh
# The tests of the signing: packaging/test/test-sign.sh <rpm>
# Signs copies of the RPM with packaging/sign.sh and keys the test makes itself, never the
# person's or the repository's keys.
# Needs: rpm-sign gnupg2
# Exit 0 when every test passes, 1 when one fails, 2 when it is used wrongly.
set -eu

if [ $# -ne 1 ] || [ ! -f "$1" ]; then
  echo "usage: test-sign.sh <rpm>" >&2
  exit 2
fi
here=$(cd "$(dirname "$0")/../.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failed=0
ok() { echo "ok $1"; }
fail() { echo "FAILED $1: $2" >&2; failed=1; }

# Two keys of the test's own, each with no passphrase, in a GnuPG home of its own.
GNUPGHOME=$tmp/gnupg
export GNUPGHOME
mkdir -m 0700 "$GNUPGHOME"
for who in one two; do
  gpg --batch --quiet --passphrase '' --quick-gen-key "test $who <$who@invalid>" rsa3072 sign never 2>/dev/null
  gpg --batch --armor --export "$who@invalid" >"$tmp/$who.pub"
  gpg --batch --armor --export-secret-keys "$who@invalid" >"$tmp/$who.key"
done
# sign.sh must not find the keys here: it is given the secret key alone.
rm -rf "$GNUPGHOME"
mkdir -m 0700 "$GNUPGHOME"

# Whether an RPM is signed by the key of a public key file, checked in an rpm database of its own.
signed_by() {
  db=$(mktemp -d "$tmp/db.XXXXXX")
  rpm --dbpath "$db" --import "$1" &&
    rpm --dbpath "$db" -K "$2" 2>&1 | grep -q 'signatures OK'
}

# The key and its public file agree: the RPM is signed, and holds for that key.
cp "$1" "$tmp/a.rpm"
if RPM_SIGNING_KEY=$(cat "$tmp/one.key") sh "$here/packaging/sign.sh" "$tmp/one.pub" "$tmp/a.rpm" >"$tmp/a.log" 2>&1 &&
  signed_by "$tmp/one.pub" "$tmp/a.rpm"; then
  ok test_sign_signs
else
  fail test_sign_signs "the RPM is not signed by the key: $(cat "$tmp/a.log")"
fi

# The secret key is not the key of the public file: refused with 1, and the RPM is as it was.
cp "$1" "$tmp/b.rpm"
status=0
RPM_SIGNING_KEY=$(cat "$tmp/one.key") sh "$here/packaging/sign.sh" "$tmp/two.pub" "$tmp/b.rpm" >"$tmp/b.log" 2>&1 || status=$?
if [ "$status" = 1 ] && cmp -s "$1" "$tmp/b.rpm"; then
  ok test_sign_refuses_other_key
else
  fail test_sign_refuses_other_key "exit $status, or the RPM changed: $(cat "$tmp/b.log")"
fi

# No secret key: refused with 1, and the RPM is as it was.
cp "$1" "$tmp/c.rpm"
status=0
env -u RPM_SIGNING_KEY sh "$here/packaging/sign.sh" "$tmp/one.pub" "$tmp/c.rpm" >"$tmp/c.log" 2>&1 || status=$?
if [ "$status" = 1 ] && cmp -s "$1" "$tmp/c.rpm"; then
  ok test_sign_refuses_no_key
else
  fail test_sign_refuses_no_key "exit $status, or the RPM changed: $(cat "$tmp/c.log")"
fi

# No public key file: refused with 1, and the RPM is as it was.
cp "$1" "$tmp/d.rpm"
status=0
RPM_SIGNING_KEY=$(cat "$tmp/one.key") sh "$here/packaging/sign.sh" "$tmp/none.pub" "$tmp/d.rpm" >"$tmp/d.log" 2>&1 || status=$?
if [ "$status" = 1 ] && cmp -s "$1" "$tmp/d.rpm"; then
  ok test_sign_refuses_no_public_key
else
  fail test_sign_refuses_no_public_key "exit $status, or the RPM changed: $(cat "$tmp/d.log")"
fi

exit "$failed"
