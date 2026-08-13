#!/usr/bin/env bash
set -euo pipefail

#
# Run tests for all the projects in the workspace. If `test-runner` is
# implemented in multiple languages, all implementations of it will be used on
# all the projects.
#

only_project=""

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
  *)
    echo "Unknown argument: $1"
    exit 1
    ;;
  esac
done

# Supported languages
langs=(
  rust
)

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
  *)
    echo "Unsupported language: $lang"
    exit 1
    ;;
  esac
}

project_binary() {
  local project="$1"
  local lang="$2"

  case "$lang" in
  rust)
    echo "${project}/${lang}/target/debug/${project}"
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
  local binary

  build_project "$project" "$lang"
  binary=$(project_binary "$project" "$lang")

  for test_runner in "${test_runners[@]}"; do
    # test-runner is a special case. We must instead invoke its own test script.
    if [[ "$project" = "test-runner" ]]; then
      "${project}/run-tests.sh" "${test_runner}"
    else
      echo "$test_runner" "$binary" -- "${project}/"tests/*.txt
      "$test_runner" "$binary" -- "${project}/"tests/*.txt
    fi
  done
}

# Determine which test-runners are available, and build them.
for lang in "${langs[@]}"; do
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
