#!/usr/bin/env bash
set -euo pipefail

repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
installer="$repo_root/packaging/forja-node/forja-install-deps"
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT

mockbin="$tmp/mockbin"
mkdir -p "$mockbin"
cat >"$mockbin/apt-get" <<'MOCK'
#!/usr/bin/env bash
printf 'apt-get %s\n' "$*" >>"$FORJA_TEST_LOG"
MOCK
chmod +x "$mockbin/apt-get"
cat >"$mockbin/apt-cache" <<'MOCK'
#!/usr/bin/env bash
if [[ $1 != policy ]]; then
    echo "unexpected apt-cache command: $*" >&2
    exit 2
fi
if [[ ${FORJA_TEST_T64:-0} == 1 && $2 == *t64 ]]; then
    printf '%s\n' "$2:" '  Installed: (none)' '  Candidate: 1.0'
elif [[ $2 == *t64 ]]; then
    printf '%s\n' "$2:" '  Installed: (none)' '  Candidate: (none)'
else
    printf '%s\n' "$2:" '  Installed: (none)' '  Candidate: 1.0'
fi
MOCK
chmod +x "$mockbin/apt-cache"
FORJA_TEST_LOG="$tmp/apt22.log" PATH="$mockbin:$PATH" "$installer"
grep -Fq 'apt-get install -y libfdt1 libglib2.0-0 libpixman-1-0 libcap-ng0 libattr1 libnuma1 libgcrypt20 libgnutls30 libseccomp2 libzstd1 zstd' "$tmp/apt22.log"
FORJA_TEST_LOG="$tmp/apt26.log" FORJA_TEST_T64=1 PATH="$mockbin:$PATH" "$installer"
grep -Fq 'apt-get install -y libfdt1 libglib2.0-0t64 libpixman-1-0 libcap-ng0 libattr1 libnuma1 libgcrypt20 libgnutls30t64 libseccomp2 libzstd1 zstd' "$tmp/apt26.log"

rm "$mockbin/apt-get"
mkdir -p "$tmp/empty"
if FORJA_TEST_LOG="$tmp/no-apt.log" PATH="$tmp/empty" /bin/bash "$installer" >/dev/null 2>&1; then
    echo 'runtime installer unexpectedly accepted a non-Ubuntu host' >&2
    exit 1
fi

echo 'Forja runtime dependency installation passed.'
