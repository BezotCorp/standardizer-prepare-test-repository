#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$ROOT"

if ! command -v git >/dev/null 2>&1; then
  printf 'Required tool not found: git\n' >&2
  exit 1
fi


# shellcheck source-path=SCRIPTDIR
# shellcheck source=local/install-standardizer.sh
source "./scripts/local/install-standardizer.sh"
install_standardizer

./.githooks/install

printf 'Development environment ready.\n'
