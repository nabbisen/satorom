satorom {version}
built from commit {commit}
for Linux on a machine of the kind {machine}

The file satorom is the program. It needs no library of the system.

The guide is at https://nabbisen.github.io/satorom/

Before you install it, verify the archive that you downloaded. With the
archive and the file SHA256SUMS of the same release in one folder:

  sha256sum --check --ignore-missing SHA256SUMS
  gh attestation verify satorom-{version}-linux-{machine}.tar.gz --repo nabbisen/satorom

The first command says that the file is the one that the release lists. The
second says that a workflow of the repository built it. It needs gh, the
command-line program of GitHub, signed in.

LICENSE holds the license of satorom. The folder licenses/ says under which
licenses the packages are that the program is built from.
