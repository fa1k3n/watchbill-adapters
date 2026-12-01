# The package that `dnf install watchbill-adapters` takes: the adapter files of adapters/, under
# /usr/share/watchbill/adapters. packaging/rpm.sh builds it from a checkout.
# The version is written here and nowhere else. A release tag must be it (packaging/check-tag.sh).

Name:           watchbill-adapters
Version:        0.1.0
Release:        1%{?dist}
Summary:        The adapters of watchbill: one file for each outside tool

License:        Apache-2.0
URL:            https://github.com/fa1k3n/watchbill-adapters
Source:         %{name}-%{version}.tar.gz
BuildArch:      noarch

# The interface of the adapters, which the RPM of wb provides (fa1k3n/watchbill#188): any 1.x from
# 1.0, not a range of wb. So dnf refuses only a real mismatch, and a wb that keeps the interface
# needs no release here.
Requires:       watchbill-adapter-interface >= 1.0
Requires:       watchbill-adapter-interface < 2
# The step that turns a tool's answer into the word of wb is a jq program.
Requires:       jq

%description
The adapters of wb, the command of watchbill. An adapter tells wb how to work
with one outside tool, such as a tracker, a git server or a CI. It is one YAML
file to a tool, which wb reads and runs.

%prep
%autosetup -n %{name}-%{version}

%build
# Nothing to build: the adapters are YAML files.

%install
install -d -m 0755 %{buildroot}%{_datadir}/watchbill/adapters
# Every file adapters/*.yml. The package may hold none. Anything under adapters/ that is not a
# regular file named *.yml, or that starts with a dot, stops the build, naming it: wb reads every
# file of the folder, so none is left out without a word, and a symlink is not followed into the RPM.
# adapters itself is a real folder or is not there: a symlink is not followed, and a file is no folder.
if [ -L adapters ] || { [ -e adapters ] && [ ! -d adapters ]; }; then
  echo "adapters is not a real folder: it is a symlink or a file" >&2
  exit 1
fi
if [ -d adapters ]; then
  other=$(find adapters -mindepth 1 \( ! -type f -o ! -name '*.yml' -o -name '.*' \) -print)
  if [ -n "$other" ]; then
    echo "adapters/ holds what is not adapters/*.yml: $other" >&2
    exit 1
  fi
fi
for f in adapters/*.yml; do
  [ -e "$f" ] || continue
  install -m 0644 "$f" %{buildroot}%{_datadir}/watchbill/adapters/
done

# The folder of wb is owned with wb's RPM, which the interface brings. The folder of the adapters
# is this package's, with every file in it.
%files
%license LICENSE
%doc README.md
%dir %{_datadir}/watchbill
%{_datadir}/watchbill/adapters/
