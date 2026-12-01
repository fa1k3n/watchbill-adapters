#!/bin/sh
# The tests of the install: packaging/test/test-install.sh <rpm>
# Installs the RPM with dnf beside a stand-in for wb that provides the interface of the adapters
# (packaging/test/standin.spec), and checks that dnf refuses it beside one that does not fit.
# It installs and removes packages, so it runs only as root in a container.
# Needs: dnf rpm-build, and the distribution's repositories for jq.
# Exit 0 when every test passes, 1 when one fails, 2 when it is used wrongly.
set -eu

if [ $# -ne 1 ] || [ ! -f "$1" ]; then
  echo "usage: test-install.sh <rpm>" >&2
  exit 2
fi
if [ "$(id -u)" != 0 ] || { [ ! -e /run/.containerenv ] && [ ! -e /.dockerenv ]; }; then
  echo "test-install.sh installs packages: it runs only as root in a container" >&2
  exit 2
fi
here=$(cd "$(dirname "$0")/../.." && pwd)
rpm=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
failed=0
ok() { echo "ok $1"; }
fail() { echo "FAILED $1: $2" >&2; failed=1; }

# The stand-in at each version the tests need.
for iface in 0.9 1.0 1.3 2.0; do
  rpmbuild -bb "$here/packaging/test/standin.spec" --define "_topdir $tmp/standin" \
    --define "iface $iface" >"$tmp/standin.log" 2>&1 || {
    cat "$tmp/standin.log" >&2
    exit 1
  }
done
standin() { find "$tmp/standin/RPMS" -name "watchbill-interface-standin-$1-*.rpm"; }

# Nothing of a test is left for the next.
clean() {
  dnf remove -y -q watchbill-adapters watchbill-interface-standin >/dev/null 2>&1 || true
}

# Beside an interface it fits, the package is installed.
fits() {
  clean
  if dnf install -y -q "$(standin "$2")" "$rpm" >"$tmp/log" 2>&1 && rpm -q watchbill-adapters >/dev/null; then
    ok "$1"
  else
    fail "$1" "not installed beside the interface $2: $(tail -n 5 "$tmp/log")"
  fi
  clean
}

# Beside an interface it does not fit, or none, dnf refuses it for the interface, and installs nothing.
refused() {
  clean
  status=0
  if [ -n "$2" ]; then
    dnf install -y -q "$(standin "$2")" "$rpm" >"$tmp/log" 2>&1 || status=$?
  else
    dnf install -y -q "$rpm" >"$tmp/log" 2>&1 || status=$?
  fi
  if [ "$status" != 0 ] && ! rpm -q watchbill-adapters >/dev/null 2>&1 &&
    grep -q 'watchbill-adapter-interface' "$tmp/log"; then
    ok "$1"
  else
    fail "$1" "dnf did not refuse it for the interface (exit $status): $(tail -n 5 "$tmp/log")"
  fi
  clean
}

fits test_install_beside_interface_1_0 1.0
fits test_install_beside_interface_1_3 1.3
refused test_install_refused_beside_interface_0_9 0.9
refused test_install_refused_beside_interface_2_0 2.0
refused test_install_refused_with_no_interface ""

exit "$failed"
