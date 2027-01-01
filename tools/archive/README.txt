satorom {version}
built from commit {commit}
for Linux on a machine of the kind {machine}

The file satorom is the program. It needs no library of the system.

The guide is at https://nabbisen.github.io/satorom/

Before you install it, verify the archive that you downloaded. With the
archive and the file SHA256SUMS of the same release in one folder:

  sha256sum --check --ignore-missing SHA256SUMS
  gh attestation verify satorom-{version}-linux-{machine}.tar.gz \
    --repo nabbisen/satorom \
    --signer-workflow nabbisen/satorom/.github/workflows/release.yml \
    --source-ref refs/tags/{version}

The first command says that the file is the one that the release lists. The
second says that the workflow of releases of the repository built it for the
tag {version}. It needs gh, the command-line program of GitHub, in release
2.102.0 or later, signed in to GitHub.

LICENSE and NOTICE are the license and the notice of satorom. The folder
licenses/ holds the licenses of everything else that is in the program.
