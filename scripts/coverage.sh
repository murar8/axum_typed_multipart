#!/usr/bin/env bash
# Runs tests with coverage and fails unless all regions and branches are covered.
set -euo pipefail

export RUSTC_BOOTSTRAP=1 # unstable --branch and coverage(off) on stable

cargo llvm-cov --workspace --all-features --all-targets --branch --show-missing-lines --fail-uncovered-regions 0
cargo llvm-cov report --json --summary-only |
  jq -e '.data[0].totals.branches | .count > 0 and .covered == .count'
