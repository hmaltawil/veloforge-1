#!/usr/bin/env bash
# Photograph every scenery before and after your changes, and write a page
# showing what looks different.
#   tools/pictures/check.sh [--route NAME] [BEFORE]
# BEFORE is the version to compare with: where this branch left main, unless
# you name another (a branch, tag or commit). --route takes only the
# pictures along one route. Everything goes into target/pictures.
set -euo pipefail
cd "$(dirname "$0")/../.."
root="$PWD"
only=()
before=""
while [ $# -gt 0 ]; do
    case "$1" in
        --route)
            [ $# -ge 2 ] || { echo "--route needs the name of a route" >&2; exit 2; }
            only=(--route "$2"); shift 2 ;;
        -*) sed -n '2,8s/^# \{0,1\}//p' "$0"; exit 2 ;;
        *) before="$1"; shift ;;
    esac
done
python3 -c 'import PIL' 2>/dev/null || {
    echo "This needs Python's Pillow (Fedora: sudo dnf install python3-pillow)." >&2; exit 1; }
if [ -z "$before" ]; then
    before="$(git merge-base HEAD origin/main 2>/dev/null || git merge-base HEAD main)"
fi
before="$(git rev-parse --verify --quiet "$before^{commit}")" || {
    echo "There is no version of that name to compare with." >&2; exit 2; }

out="$root/target/pictures"
rm -rf "$out/before" "$out/after" "$out/report.html"
mkdir -p "$out"

# The version before, built from a checkout of its own.
has_before=""
if git cat-file -e "$before:src/app/pictures.rs" 2>/dev/null; then
    has_before=1
    tree="$out/source"
    git worktree remove --force "$tree" 2>/dev/null || true
    git worktree prune
    git worktree add --quiet --detach "$tree" "$before"
    trap 'git -C "$root" worktree remove --force "$tree" 2>/dev/null || true' EXIT
    echo "Building the version before ($(git log -1 --format='%h %s' "$before"))"
    # (In a build folder of its own: sharing yours, cargo takes one version
    # for the other and builds only one of them.)
    (cd "$tree" && CARGO_TARGET_DIR="$out/build" cargo build --release --locked --quiet)
    cp "$out/build/release/veloforge" "$out/veloforge-before"
else
    echo "The version before cannot take pictures yet, so there is nothing to compare with."
fi
echo "Building yours"
CARGO_TARGET_DIR="$root/target" cargo build --release --locked --quiet
cp "$root/target/release/veloforge" "$out/veloforge-after"
if [ -n "$has_before" ] && cmp -s "$out/veloforge-before" "$out/veloforge-after"; then
    echo "Both versions build to the very same program: there is nothing to compare."
fi

# On a screen of its own where there is none.
take() {
    local run=("$out/veloforge-$1" --pictures "$out/$1" "${only[@]}")
    if [ -z "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
        run=(xvfb-run -a -s "-screen 0 1440x900x24" "${run[@]}")
    fi
    "${run[@]}" 2>&1 | tee "$out/$1.log"
}
if [ -n "$has_before" ]; then
    echo "Taking the pictures before"
    # One it can't take is missing from the page; only yours have to work.
    take before || echo "The version before stopped early: see $out/before.log"
fi
echo "Taking yours"
take after

args=(--about "Before: $(git log -1 --format='%h %s' "$before"). After: $(git log -1 --format='%h %s')")
[ -z "${GITHUB_STEP_SUMMARY:-}" ] || args+=(--markdown "$GITHUB_STEP_SUMMARY")
python3 "$root/tools/pictures/compare.py" "$out/before" "$out/after" "$out/report.html" "${args[@]}"
echo "The page: $out/report.html"
