#!/usr/bin/env bash
# The single definition of "passing". Agents run it locally; CI runs the same
# script. Modes are described in docs/agents/verification.md.
#
#   scripts/check.sh fast          before every commit
#   scripts/check.sh ci            before a pull request; this is the t0 check
#   scripts/check.sh scope         what this change needs: prints scope= and cargo=
#   scripts/check.sh conformance   the kernel's Presto SQL against pinned Cube Core
#   scripts/check.sh engines       live-compiled manifest on a prepared Presto
#   scripts/check.sh engines-container  the same on a disposable pinned Presto
#   scripts/check.sh doris-container    live-compiled manifest on a disposable pinned Doris
#   scripts/check.sh druid-container    the same on a disposable pinned Druid, compared with Cube Core
#   scripts/check.sh image              build the service image and verify a container
#   scripts/check.sh java-client        build the Java client from the contract and run its tests
#   scripts/check.sh java-example       run examples/insurance-analytics end to end, on containers
#   scripts/check.sh python-client      build the Python client from the contract and run its tests
#   scripts/check.sh python-example     the same example with its Python back end
#
# BASE_REF (default origin/main) is the branch a change is compared against.

set -euo pipefail
cd "$(dirname "$0")/.."

export OPENSPEC_TELEMETRY=0
export CARGO_TERM_COLOR="${CARGO_TERM_COLOR:-always}"
# Snapshot tests never write or accept snapshots during a check.
export INSTA_UPDATE=no

MODE="${1:-}"
BASE_REF="${BASE_REF:-origin/main}"
# The OpenSpec CLI version the specs and project skills were written with.
# .github/workflows/t0.yml installs the same version.
OPENSPEC_VERSION="2.1.0"
VENDOR="vendor/cube"
UPSTREAM_WS="$VENDOR/rust/cube"

# Paths that make up the harness. Keep in step with the risk:harness rule in
# .github/workflows/gate.yml.
HARNESS_RE='^(\.github/|scripts/|\.agents/|\.claude/|\.codex/|\.omp/|docs/agents/|(.*/)?AGENTS\.md$|CLAUDE\.md$|deny\.toml$|clippy\.toml$|rustfmt\.toml$|\.rustfmt\.toml$|typos\.toml$|_typos\.toml$|taplo\.toml$|\.taplo\.toml$|rust-toolchain\.toml$)'

# A change of documentation only: design documents and their prototype, specs
# and archived changes, READMEs and any other Markdown. Such a change cannot
# alter what a crate compiles to or how a test of code ends, so `fast` and `ci`
# run the steps that read documents and leave the rest. Anything else in a
# change, one file is enough, makes it a change of code.
DOCS_RE='^(docs/|openspec/|(.*/)?[^/]+\.md$)'
# The documents that tests in crates/ read. A change to one of them still runs
# those tests, and only those; see check_document_tests.
TESTED_DOCS_RE='^(docs/design/[^/]+\.md|docs/design/cn/[^/]+\.md|docs/integration-testing[^/]*\.md|tools/integration-kit/README\.md)$'
DOCUMENT_TESTS=(-p pp-cube-conformance --test manifest --test kit)

PASSED=()
SKIPPED=()
START=$SECONDS

step() { printf '\n\033[1m▸ %s\033[0m\n' "$1"; }
ok()   { PASSED+=("$1"); }
skip() { SKIPPED+=("$1"); printf '  skipped: %s\n' "$1"; }
fail() { printf '\n\033[1mcheck %s: FAILED\033[0m at "%s" — %s\n' "$MODE" "$1" "$2" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || fail "tools" "$1 is not installed (see docs/agents/verification.md)"; }

summary() {
  local line="check $MODE: PASSED — "
  # Said in the evidence line, so that a short run is never read as a full one.
  if [[ "${SCOPE:-full}" == docs ]]; then line+="documentation only: "; fi
  line+="${#PASSED[@]} steps, ${#SKIPPED[@]} skipped, $((SECONDS - START))s"
  if (( ${#SKIPPED[@]} )); then line+=" (skipped: $(IFS=';'; echo "${SKIPPED[*]}"))"; fi
  line+=" @ $(git rev-parse --short HEAD)$(git diff --quiet HEAD -- 2>/dev/null || echo '+dirty')"
  printf '\n\033[1m%s\033[0m\n' "$line"
}

# The commit this change branched from, or empty when it cannot be found.
merge_base() { git merge-base HEAD "$BASE_REF" 2>/dev/null || true; }

# Files changed relative to the base, including uncommitted and untracked ones.
changed_files() {
  local base; base=$(merge_base)
  {
    if [[ -n "$base" ]]; then git diff --name-only "$base"; fi
    git ls-files --others --exclude-standard
  } | sort -u
}

# `docs` when every changed file is documentation and there is one; else `full`.
# No base to compare with, or nothing changed (a push to main), is `full`.
change_scope() {
  local files; files=$(changed_files | sed '/^$/d')
  if [[ -z "$(merge_base)" || -z "$files" ]]; then echo full; return; fi
  if grep -Evq "$DOCS_RE" <<<"$files"; then echo full; else echo docs; fi
}

# Whether this change needs cargo: any change of code, and a change of
# documentation that touches a document a test reads.
needs_cargo() {
  [[ "$(change_scope)" == full ]] || changed_files | grep -Eq "$TESTED_DOCS_RE"
}

# The translation of every design document: there, of the same shape and
# version, and saying what it translates. The same is held by a test in
# crates/; this is the part of it that needs no compiler.
check_design_documents() {
  step "design documents and their translations"
  local doc name cn version
  for doc in docs/design/*.md; do
    name=$(basename "$doc" .md); cn="docs/design/cn/${name}_cn.md"
    [[ -f "$cn" ]] || fail "design-documents" "$doc has no translation at $cn"
    [[ "$(grep -c '^#' "$doc")" == "$(grep -c '^#' "$cn")" ]] \
      || fail "design-documents" "$cn has another number of headings than $doc"
    grep -qF "(../$name.md)" "$cn" || fail "design-documents" "$cn does not say which document it translates"
    version=$(grep -m1 -E '^\| Version \|' "$doc" | sed -E 's/^\| Version \| *([0-9.]+).*/\1/')
    [[ -n "$version" ]] || fail "design-documents" "$doc does not state its version"
    grep -m1 -E '^\| 版本 \|' "$cn" | grep -qE "^\| 版本 \| *${version//./\\.}[^0-9.]" \
      || fail "design-documents" "$cn is not version $version, which $doc is"
  done
  ok design-documents
}

# The tests in crates/ that read documents, when this change touches a
# document they read. They need the upstream checkout to compile.
check_document_tests() {
  step "tests that read documents"
  if ! changed_files | grep -Eq "$TESTED_DOCS_RE"; then skip "tests that read documents: none of those documents changed"; return; fi
  [[ -f "$UPSTREAM_WS/Cargo.toml" ]] || fail "document-tests" "$VENDOR is not checked out; run scripts/vendor-sync.sh"
  cargo test "${DOCUMENT_TESTS[@]}" --locked || fail "document-tests" "a test that reads a document failed"
  ok document-tests
}

# A prototype is static files nobody compiles; its script has at least to parse.
check_prototype() {
  step "prototype scripts parse"
  local scripts; scripts=$(changed_files | grep -E '^docs/.*\.(js|mjs)$' || true)
  if [[ -z "$scripts" ]]; then skip "prototype scripts: none changed"; return; fi
  if ! command -v node >/dev/null 2>&1; then skip "prototype scripts: node not installed"; return; fi
  local script
  while read -r script; do
    [[ -f "$script" ]] || continue
    node --check "$script" || fail "prototype" "$script does not parse"
  done <<<"$scripts"
  ok prototype
}

check_spelling() {
  step "typos"
  need typos
  typos || fail "typos" "fix the spelling, or add a justified entry to typos.toml in a harness change"
  ok typos
}

check_vendor() {
  step "vendor: upstream checkout present and untouched"
  [[ -f "$UPSTREAM_WS/Cargo.toml" ]] || fail "vendor" "$VENDOR is not checked out; run scripts/vendor-sync.sh"
  local want have
  want=$(git ls-files -s "$VENDOR" | awk '{print $2}')
  have=$(git -C "$VENDOR" rev-parse HEAD)
  [[ "$want" == "$have" ]] || fail "vendor" "$VENDOR is at $have but the repository pins $want; run scripts/vendor-sync.sh"
  [[ -z "$(git -C "$VENDOR" status --porcelain)" ]] || fail "vendor" "files under $VENDOR were modified; vendor/ is read-only"
  ok vendor
}

check_upstream_alignment() {
  step "upstream: toolchain and [patch] match the pinned commit"
  local ours theirs
  ours=$(grep -E '^channel' rust-toolchain.toml)
  theirs=$(grep -E '^channel' "$UPSTREAM_WS/rust-toolchain.toml")
  [[ "$ours" == "$theirs" ]] || fail "upstream" "rust-toolchain.toml has '$ours', upstream has '$theirs'"
  patch_section() { awk '/^\[patch/ {on=1} /^\[/ && !/^\[patch/ {on=0} on && NF && !/^#/' "$1"; }
  diff <(patch_section Cargo.toml) <(patch_section "$UPSTREAM_WS/Cargo.toml") >/dev/null \
    || fail "upstream" "the [patch] section in Cargo.toml differs from $UPSTREAM_WS/Cargo.toml"
  ok upstream
}

check_format() {
  step "format"
  # Without --all: that flag also formats path dependencies, which are in vendor/.
  cargo fmt -- --check || fail "format" "run: cargo fmt"
  ok format
}

check_clippy() {
  step "clippy (warnings are errors)"
  cargo clippy --workspace --all-targets --locked -- -D warnings || fail "clippy" "fix the lints above"
  ok clippy
}

# Workspace crates touched by this change; empty means "test everything".
changed_crates() {
  local files; files=$(changed_files)
  if grep -Evq '^crates/[^/]+/' <<<"$files"; then return 0; fi
  sed -nE 's#^crates/([^/]+)/.*#\1#p' <<<"$files" | sort -u
}

check_tests() { # all | changed
  local args=(--workspace)
  if [[ "$1" == changed ]]; then
    local crates; crates=$(changed_crates)
    if [[ -n "$crates" ]]; then
      args=()
      while read -r c; do [[ -d "crates/$c" ]] && args+=(-p "$c"); done <<<"$crates"
      (( ${#args[@]} )) || args=(--workspace)
    fi
  fi
  step "tests (${args[*]})"
  cargo test "${args[@]}" --locked || fail "tests" "a test failed"
  if [[ -n "$(git ls-files --others --exclude-standard --ignored -- '*.snap.new' '*.pending-snap')" ]]; then
    fail "tests" "pending snapshots exist; review them with cargo insta, do not commit them"
  fi
  ok tests
}

check_lockfile() {
  step "lock file: committed and current"
  [[ -f Cargo.lock ]] || fail "lockfile" "Cargo.lock is missing"
  cargo metadata --locked --format-version 1 >/dev/null || fail "lockfile" "Cargo.lock is out of date"
  ok lockfile
}

check_deny() {
  step "cargo deny"
  need cargo-deny
  cargo deny --locked check || fail "deny" "see the advisories, bans, licences or sources above"
  ok deny
}

check_text() {
  step "typos"
  need typos
  typos || fail "typos" "fix the spelling, or add a justified entry to typos.toml in a harness change"
  ok typos
  step "taplo"
  need taplo
  taplo fmt --check || fail "taplo" "run: taplo fmt"
  ok taplo
}

check_workflows() {
  step "actionlint"
  if command -v actionlint >/dev/null 2>&1; then
    actionlint || fail "actionlint" "fix the workflow errors above"
    ok actionlint
  else
    skip "actionlint not installed"
  fi
}

check_secrets() {
  step "gitleaks"
  if command -v gitleaks >/dev/null 2>&1; then
    gitleaks dir . --no-banner --redact >/dev/null 2>&1 || fail "gitleaks" "a secret was found; run: gitleaks dir . --redact"
    ok gitleaks
  else
    skip "gitleaks not installed"
  fi
}

check_openspec() {
  step "openspec validate"
  if [[ ! -d openspec ]]; then skip "openspec not set up yet"; return; fi
  need openspec
  local have; have=$(openspec --version)
  [[ "$have" == "$OPENSPEC_VERSION" ]] || fail "openspec" "openspec $have is installed; this repository uses $OPENSPEC_VERSION"
  openspec validate --all --strict --no-interactive || fail "openspec" "fix the spec errors above"
  ok openspec
}

check_traceability() {
  step "traceability: every scenario has a test, every test names a real scenario"
  if [[ ! -d openspec/specs ]]; then skip "no specs yet"; return; fi
  scripts/traceability.sh || fail "traceability" "see the list above"
  ok traceability
}

check_harness_only() {
  step "harness-only rule"
  local base; base=$(merge_base)
  if [[ -z "$base" ]]; then skip "no $BASE_REF to compare with"; return; fi
  # The change that introduces the harness is the one exception.
  if ! git cat-file -e "$base:scripts/check.sh" 2>/dev/null; then
    skip "harness-only rule (the base has no harness yet)"; return
  fi
  local files harness other
  files=$(changed_files)
  harness=$(grep -E "$HARNESS_RE" <<<"$files" || true)
  other=$(grep -Ev "$HARNESS_RE" <<<"$files" | sed '/^$/d' || true)
  if [[ -n "$harness" && -n "$other" ]]; then
    printf 'Harness files:\n%s\n\nOther files:\n%s\n' "$harness" "$other"
    fail "harness-only" "harness changes travel alone; split this change"
  fi
  ok harness-only
}

case "$MODE" in
  fast|ci) SCOPE=$(change_scope) ;;
esac

case "$MODE" in
  scope)
    # For the workflow: what to install and check out before `ci`.
    echo "scope=$(change_scope)"
    if needs_cargo; then echo "cargo=yes"; else echo "cargo=no"; fi
    exit 0
    ;;
  fast)
    if [[ "$SCOPE" == docs ]]; then
      check_design_documents
      check_document_tests
      check_prototype
      check_spelling
      summary
      exit 0
    fi
    check_vendor
    check_format
    check_clippy
    check_tests changed
    ;;
  ci)
    if [[ "$SCOPE" == docs ]]; then
      check_design_documents
      check_document_tests
      check_prototype
      check_spelling
      check_secrets
      check_openspec
      check_traceability
      check_harness_only
      summary
      exit 0
    fi
    step "delivery controller tests"
    python3 -B -m unittest discover -s scripts/tests || fail "delivery-tests" "fix controller regressions"
    ok delivery-tests
    check_vendor
    check_upstream_alignment
    check_lockfile
    check_format
    check_clippy
    check_tests all
    check_deny
    check_text
    check_workflows
    check_secrets
    check_openspec
    check_traceability
    check_harness_only
    ;;
  doris-container)
    engine_venv="$(git rev-parse --git-path doris-python)"
    if [[ ! -x "$engine_venv/bin/python" ]]; then
      python3 -m venv "$engine_venv"
    fi
    "$engine_venv/bin/python" -m pip --disable-pip-version-check install -q -r scripts/engines/doris-requirements.txt
    "$engine_venv/bin/python" scripts/engines/doris-container.py
    exit $?
    ;;
  druid-container)
    python3 scripts/engines/druid-container.py
    exit $?
    ;;
  engines-container)
    python3 scripts/engines/presto-container.py
    exit $?
    ;;
  engines)
    python3 scripts/engines/presto.py
    exit $?
    ;;
  image)
    scripts/image-check.sh
    exit $?
    ;;
  conformance)
    python3 scripts/engines/cube-core.py
    exit $?
    ;;
  java-client)
    # The JDK is the caller's: JAVA_HOME decides which Java the client is proved on.
    command -v mvn >/dev/null || { echo "check java-client: NOT RUN — Maven is needed" >&2; exit 2; }
    java_version="$(mvn --version 2>/dev/null | sed -n 's/^Java version: \([^,]*\),.*/\1/p')"
    if mvn --quiet --batch-mode --file clients/java/pom.xml verify; then
      tests="$(cat clients/java/target/surefire-reports/*.txt 2>/dev/null | sed -n 's/^Tests run: \([0-9]*\), Failures: 0, Errors: 0, Skipped: 0.*/\1/p' | paste -sd+ - | bc)"
      [[ "${tests:-0}" -gt 0 ]] || { echo "check java-client: FAILED — no test ran" >&2; exit 1; }
      echo "check java-client: PASSED — $tests tests on Java $java_version"
      exit 0
    fi
    echo "check java-client: FAILED — on Java $java_version" >&2
    exit 1
    ;;
  java-example|python-example)
    # The example reports its own questions; its last lines are the evidence.
    log="$(mktemp)"
    if examples/insurance-analytics/run.sh "${MODE%-example}" > "$log" 2>&1; then
      grep -E '^[0-9]+ questions asked' "$log" | tail -1
      rm -f "$log"
      echo "check $MODE: PASSED — examples/insurance-analytics on real containers"
      exit 0
    fi
    # The example's output holds no secret: its rows are the fixture's and the
    # tokens are never printed.
    tail -40 "$log" >&2
    rm -f "$log"
    echo "check $MODE: FAILED" >&2
    exit 1
    ;;
  python-client)
    # The interpreter is the caller's: PYTHON decides which Python the client is proved on.
    python="${PYTHON:-python3}"
    command -v "$python" >/dev/null || { echo "check python-client: NOT RUN — $python is needed" >&2; exit 2; }
    python_version="$("$python" -c 'import platform; print(platform.python_version())')"
    work="$(mktemp -d)"
    trap 'rm -rf "$work"' EXIT
    log="$work/log"
    # As a caller installs it: an environment of its own, the package built from
    # the contract of this checkout, then its tests against what was installed.
    if "$python" -m venv "$work/venv" > "$log" 2>&1 \
        && "$work/venv/bin/pip" --quiet --disable-pip-version-check install --upgrade pip >> "$log" 2>&1 \
        && "$work/venv/bin/pip" --quiet --disable-pip-version-check install clients/python >> "$log" 2>&1 \
        && (cd "$work" && "$work/venv/bin/python" -W ignore::Warning -m unittest discover \
              -s "$OLDPWD/clients/python/tests" -t "$OLDPWD/clients/python/tests") >> "$log" 2>&1; then
      tests="$(sed -n 's/^Ran \([0-9]*\) tests.*/\1/p' "$log" | tail -1)"
      [[ "${tests:-0}" -gt 0 ]] || { echo "check python-client: FAILED — no test ran" >&2; exit 1; }
      echo "check python-client: PASSED — $tests tests on Python $python_version"
      exit 0
    fi
    tail -30 "$log" >&2
    echo "check python-client: FAILED — on Python $python_version" >&2
    exit 1
    ;;
  *)
    echo "usage: scripts/check.sh fast|ci|conformance|engines|engines-container|doris-container|druid-container|image|java-client|java-example|python-client|python-example" >&2
    exit 64
    ;;
esac

summary
