#!/usr/bin/env bash
set -euo pipefail
# shellcheck source-path=SCRIPTDIR

# shellcheck source=../common/install-standardizer.sh
source "$(dirname "${BASH_SOURCE[0]}")/../common/install-standardizer.sh"

DIRECTORY="$RUNNER_TEMP/standardizer/bin"

standardizer_install_latest "$RUNNER_OS" "$RUNNER_ARCH" "$DIRECTORY"

if [ "$RUNNER_OS" = "Windows" ]; then
  cygpath -w "$DIRECTORY" >> "$GITHUB_PATH"
else
  printf '%s\n' "$DIRECTORY" >> "$GITHUB_PATH"
fi
