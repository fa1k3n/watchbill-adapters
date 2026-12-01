# A stand-in for wb's RPM, for packaging/test/test-install.sh alone.
# It provides the interface of the adapters at the version the test gives, and nothing else:
#   rpmbuild -bb packaging/test/standin.spec --define "iface 1.0"
# Until fa1k3n/watchbill#188 is released, no wb provides the interface, so the test needs this.

Name:           watchbill-interface-standin
Version:        %{iface}
Release:        1
Summary:        A stand-in that provides the interface of the adapters, for tests only
License:        Apache-2.0
URL:            https://github.com/fa1k3n/watchbill-adapters
BuildArch:      noarch

Provides:       watchbill-adapter-interface = %{iface}

%description
A stand-in for the RPM of wb, for the tests of watchbill-adapters only.
It provides watchbill-adapter-interface at the version the test gives.

%files
