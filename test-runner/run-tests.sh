#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 <test-runner>"
  exit 1
fi

root="$(dirname "$0")"

# Test runner itself is a special case as it needs to run custom commands in
# order to be viable.
test_runner="$1"

tests=(
  echo
  yes
  cat
)

for command in "${tests[@]}"; do
  "${test_runner}" "${command}" -- "${root}/tests/${command}.txt"
  echo
done
