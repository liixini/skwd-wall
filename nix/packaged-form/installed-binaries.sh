#!/usr/bin/env bash
set -euo pipefail

readonly REQUIRED=(
    skwd-wall-v2 skwd-walld skwd-helm skwd-wall-scan skwd-wall-effects skwd-wall-draw
    skwd-paper-v2 skwd-wall-vk skwd-wall-still skwd-lens
)
readonly DEADLINE_SECONDS=15
readonly ELF_MAGIC=7f454c46

failed=0

problem() {
    printf '%s\n' "$1" >&2
    failed=1
}

run_binary() {
    local path=$1 output status=0
    output=$(timeout "$DEADLINE_SECONDS" "$path" --version </dev/null 2>&1) || status=$?
    printf '%s: %s\n' "$path" "$output"
    [[ $status -eq 0 ]] || problem "$path --version exited $status"
}

check_linkage() {
    local path=$1 linkage missing
    [[ $(od -An -tx1 -N4 "$path" | tr -d ' ') == "$ELF_MAGIC" ]] || return 0
    linkage=$(ldd "$path" 2>&1) || true
    if missing=$(grep -F 'not found' <<<"$linkage"); then problem "$path: $missing"; fi
}

installed=' '
while IFS= read -r path; do
    [[ -f $path && ! -L $path ]] || continue
    check_linkage "$path"
    [[ $path == */bin/skwd-* ]] || continue
    installed+="${path##*/} "
    run_binary "$path"
done
for name in "${REQUIRED[@]}"; do
    [[ $installed == *" $name "* ]] || problem "$name is not installed"
done
exit "$failed"
