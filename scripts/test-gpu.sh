#!/bin/sh
set -eu

cd "$(dirname "$0")/.."

usage() {
    printf '%s\n' 'test-gpu.sh [--validate] [libtest filter or flag]...'
}

VALIDATE=0
case "${1:-}" in
    --validate) VALIDATE=1; shift ;;
    -h|--help) usage; exit 0 ;;
esac

PROBE_FILES=SKWD_SHARP_PROBE_FILES
PROBES='sharp_step_probe sharp_scroll_probe'
if [ -z "$(printenv "$PROBE_FILES" || true)" ]; then
    for probe in $PROBES; do
        set -- "$@" --skip "$probe"
    done
fi

LOG="${CARGO_TARGET_DIR:-target}/vulkan-validation.log"
LOADED='Insert(ed|ing)? instance layer "VK_LAYER_KHRONOS_validation"'
ERROR='Validation Error'
WARNING='Validation Warning'
WRAP=
export CARGO_PROFILE_RELEASE_PANIC=unwind

run() {
    python3 scripts/with-render-inputs.py $WRAP cargo test --locked --release --features obs-heap --bin skwd-wall -- --ignored --test-threads=1 "$@"
}

if [ "$VALIDATE" -eq 0 ]; then
    run "$@"
    exit
fi

export VK_LOADER_LAYERS_ENABLE='*validation'
export VK_LOADER_DEBUG=layer
export VK_KHRONOS_VALIDATION_UNIQUE_HANDLES=false
export VK_KHRONOS_VALIDATION_REPORT_FLAGS=error,warn,info
export VK_KHRONOS_VALIDATION_DEBUG_ACTION=VK_DBG_LAYER_ACTION_LOG_MSG
WRAP='stdbuf -oL'

mkdir -p "$(dirname "$LOG")"
RUN_LOG="$LOG.$$"
STATUS="$RUN_LOG.status"
trap 'rm -f "$RUN_LOG" "$STATUS"' EXIT
trap 'exit 1' INT TERM HUP
{
    code=0
    run "$@" 2>&1 || code=$?
    echo "$code" >"$STATUS"
} | tee "$RUN_LOG"
status=$(cat "$STATUS")

instances=$(grep -ciE "$LOADED" "$RUN_LOG" || true)
errors=$(grep -c "$ERROR" "$RUN_LOG" || true)
warnings=$(grep -c "$WARNING" "$RUN_LOG" || true)
cp -f "$RUN_LOG" "$LOG"
echo "validation: $instances instances, $errors errors, $warnings warnings, log at $LOG"
if [ "$instances" -eq 0 ]; then
    echo "no Vulkan instance loaded the validation layer: the filter selected no GPU test, or vulkan-validation-layers is not installed" >&2
    exit 1
fi
if [ "$errors" -gt 0 ]; then
    exit 1
fi
exit "$status"
