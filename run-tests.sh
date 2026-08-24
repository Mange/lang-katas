#!/usr/bin/env bash
set -euo pipefail

#
# Run tests for all the projects in the workspace. If `test-runner` is
# implemented in multiple languages, all implementations of it will be used on
# all the projects.
#

only_project=""
only_lang=""

while [[ "$#" -gt 0 ]]; do
  case "$1" in
  --help)
    echo "Usage: $0 [--project <project>]"
    exit 0
    ;;
  --project)
    only_project="$2"
    shift 2
    ;;
  --lang)
    only_lang="$2"
    shift 2
    ;;
  *)
    echo "Unknown argument: $1"
    exit 1
    ;;
  esac
done

# Supported languages
all_langs=(
  c
  odin
  rust
)

langs=("${all_langs[@]}")
if [[ -n "$only_lang" ]]; then
  langs=("$only_lang")
fi

test_runners=()

build_project() {
  local project="$1"
  local lang="$2"

  case "$lang" in
  rust)
    (
      cd "${project}/rust"
      cargo test
      cargo build --quiet
    )
    ;;
  c)
    (
      cd "${project}/c"
      make
    )
    ;;
  odin)
    (
      cd "${project}/odin"
      odin test tests
      mkdir -p bin
      odin build -debug -out="bin/${project}" .
    )
    ;;
  *)
    echo "Unsupported language: $lang"
    exit 1
    ;;
  esac
}

build_binary_cmd() {
  local -n retarray="$1" || return 1
  local project="$2"
  local lang="$3"

  if [[ "$lang" == c ]]; then
    retarray=(valgrind --quiet)
  fi

  retarray+=("$(project_binary "$project" "$lang")")
}

project_binary() {
  local project="$1"
  local lang="$2"

  case "$lang" in
  rust)
    echo "${project}/${lang}/target/debug/${project}"
    ;;
  c)
    echo "${project}/${lang}/bin/${project}"
    ;;
  odin)
    echo "${project}/${lang}/bin/${project}"
    ;;
  *)
    echo "Unsupported language: $lang"
    exit 1
    ;;
  esac
}

test_project() {
  local project="$1"
  local lang="$2"
  local testdir="${project}/tests"
  local binary_cmd

  build_project "$project" "$lang"

  declare -a binary_cmd
  build_binary_cmd binary_cmd "$project" "$lang"

  for test_runner in "${test_runners[@]}"; do
    # test-runner is a special case. We must instead invoke its own test script.
    if [[ "$project" = "test-runner" ]]; then
      "${project}/run-tests.sh" "${test_runner}"
    else
      # Remove old Valgrind cores that may be lying around before running
      # Valgrind again.
      if [[ "${binary_cmd[0]}" == "valgrind" ]]; then
        rm -f vgcore.*
      fi

      echo "$test_runner" "${binary_cmd[@]}" -- "${project}/"tests/*.txt
      "$test_runner" "${binary_cmd[@]}" -- "${project}/"tests/*.txt
    fi
  done
}

# Determine which test-runners are available, and build them.
for lang in "${all_langs[@]}"; do
  # Skip test-runner implementations that do not exist
  if [ ! -d "test-runner/${lang}" ]; then
    continue
  fi

  echo ">> Building test-runner/${lang}"
  build_project "test-runner" "$lang"
  runner="$(project_binary "test-runner" "$lang")"
  test_runners+=("$runner")
done

for testdir in */tests; do
  project=$(basename "$(dirname "$testdir")")

  if [[ -n "$only_project" && "$project" != "$only_project" ]]; then
    continue
  fi

  for lang in "${langs[@]}"; do
    # Skip implementations that do not exist
    if [ ! -d "${project}/${lang}" ]; then
      continue
    fi

    test_project "$project" "$lang"
  done
done
