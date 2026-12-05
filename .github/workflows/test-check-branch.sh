#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export BASH_ENV="$work/commands"
cat > "$BASH_ENV" <<'SHIMS'
git() {
    case "$1" in
        rev-parse) echo tree ;;
        merge-base) echo base ;;
        status) [[ "$BRANCH_CASE" != unreadable-status ]] ;;
        diff)
            case "$BRANCH_CASE:$2" in
                unreadable-diff:--name-only|bad-revision:-U0) return 7 ;;
                wide:--name-only)
                    printf '%s\0' RefRain/view.ts Tool.lean
                    printf -v suffix '%080d' 0
                    for ((i=0;i<12000;i++)); do printf 'docs/%s-%05d.md\0' "$suffix" "$i"; done
                    ;;
                bad-selection:--name-only) printf '%s\0' 'Tools/xtask/src/main.rs' ;;
                translation:--name-only) printf '%s\0' 'Sprawling/city/skills/translation/check.ts' ;;
                no-dependent-tests:-U0) printf '+fn sample() {}\n' ;;
                no-dependent-tests:--name-only) printf 'Sprawling/unit/src/sample.rs\n' ;;
            esac
            ;;
        grep) return 1 ;;
    esac
}

just() {
    printf '%s\n' "$1"
    case "$BRANCH_CASE:$*" in
        bad-selection:branch-tests*|"translation:verify-sources --full --scope-base base") return 1 ;;
    esac
}

cargo() {
    case "$1 ${2:-}" in
        'xtask members')
            case "$3" in
                --owning)
                    cat >/dev/null
                    if [[ "$BRANCH_CASE" == bad-selection ]]; then echo xtask; fi
                    ;;
                --dir) echo Sprawling/dependent ;;
            esac
            ;;
        'tree --workspace') printf '%s\n' unit dependent ;;
        'xtask gates') echo artifact-gates ;;
    esac
}
SHIMS

fail() {
    cat "$work/output" >&2
    echo "test-check-branch: $BRANCH_CASE: $*" >&2
    exit 1
}

run() {
    export BRANCH_CASE="$1"
    export CARGO_TARGET_DIR="$work/$1"
    marker="$CARGO_TARGET_DIR/check-branch/tree-base.ok"
    if [[ "$BRANCH_CASE" == unreadable-status ]]; then
        mkdir -p "$(dirname "$marker")"
        touch "$marker"
    fi
    local expected="$2" result=0
    shift 2
    command just --justfile "$root/justfile" "$@" >"$work/output" 2>&1 || result=$?
    if [[ "$result" != "$expected" ]]; then fail "exit $result, expected $expected"; fi
}

run unreadable-status 2 check-branch
if grep -qF 'already green' "$work/output"; then fail 'reused the cached verdict'; fi
run unreadable-diff 2 check-branch
[[ ! -e "$marker" ]] || fail 'recorded a green verdict'
run bad-selection 1 check-branch
[[ ! -e "$marker" ]] || fail 'recorded a green verdict'
grep -qx 'deny' "$work/output" || fail 'skipped an independent check after selection failed'
run translation 1 check-branch
grep -qx 'verify-sources' "$work/output" || fail 'omitted the source graph for a translation-only diff'
grep -qx 'deny' "$work/output" || fail 'skipped an independent check after the source graph failed'
if grep -qx 'client-checks' "$work/output"; then fail 'ran the client lane for a translation-only diff'; fi
[[ ! -e "$marker" ]] || fail 'recorded a green verdict'
run wide 0 check-branch
for lane in build-web client-checks artifact-gates models; do
    grep -qx "$lane" "$work/output" || fail "omitted $lane for a wide diff"
done
[[ -e "$marker" ]] || fail 'did not record a green verdict'
run no-dependent-tests 0 branch-tests base unit
grep -qx 'package(unit)' "$work/output" || fail 'lost the changed package when no dependent test matched'
run bad-revision 2 branch-tests base unit

echo 'test-check-branch: rejected input failures, preserved empty matches and ran wide-diff checks'
