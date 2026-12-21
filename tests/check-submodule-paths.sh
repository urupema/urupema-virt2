#!/bin/sh
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT

cat >"$scratch/git" <<'EOF'
#!/bin/sh
set -eu
printf '%s\n' "$*" >>"$GIT_LOG"
case "$*" in
    "-C "*" rev-parse --show-toplevel")
        printf '%s\n' "$GIT_TEST_ROOT"
        ;;
    "submodule update --init external/qemu/roms/seabios")
        ;;
    "submodule status"|"submodule status "*)
        printf '%s\n' '-0123456789abcdef external/qemu/roms/seabios'
        ;;
    *)
        exit 1
        ;;
esac
EOF
chmod +x "$scratch/git"

GIT="$scratch/git" \
GIT_LOG="$scratch/git.log" \
GIT_TEST_ROOT="$scratch" \
    "$repo/src/qemu/scripts/git-submodule.sh" update roms/seabios

grep -Fx 'submodule update --init external/qemu/roms/seabios' "$scratch/git.log" >/dev/null
