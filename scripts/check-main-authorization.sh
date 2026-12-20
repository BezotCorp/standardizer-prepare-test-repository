#!/usr/bin/env bash
set -euo pipefail

REPO="${GITHUB_REPOSITORY}"

MAIN_SHA=$(gh api \
  "repos/$REPO/git/ref/heads/main" \
  --jq .object.sha)

PROCESSING_SHA=$(./scripts/release-merge-source.sh "$MAIN_SHA")
PROCESSING_SHA="${PROCESSING_SHA:-$MAIN_SHA}"

RUN_ID=$(gh api \
  "repos/$REPO/actions/workflows/global-orchestrator.yml/runs?branch=main&event=push&head_sha=$PROCESSING_SHA&per_page=1" \
  --jq '.workflow_runs[0].id // empty')

if [ -z "$RUN_ID" ]; then
  echo "No main processing run found."
  exit 0
fi

authorization_result() {
  local attempt jobs result

  attempt=$(gh api "repos/$REPO/actions/runs/$RUN_ID" --jq .run_attempt) || return 1

  for ((; attempt >= 1; attempt--)); do
    jobs=$(gh api --paginate \
      "repos/$REPO/actions/runs/$RUN_ID/attempts/$attempt/jobs?per_page=100" \
      --jq '.jobs[] | {name, status, conclusion}') || return 1

    result=$(jq -rs --arg name "main / authorize / authorization ($MAIN_SHA)" '
      map(select(.name == $name))
      | first
      | if . == null then empty
        elif .status != "completed" then "pending"
        else .conclusion end
    ' <<< "$jobs") || return 1

    if [ -n "$result" ]; then
      printf '%s\n' "$result"
      return
    fi

    if jq -es 'any(.[]; (.name | startswith("main / ")) and (.name | startswith("main / sync / ") | not))' \
      <<< "$jobs" >/dev/null; then
      # This attempt processes main again. Do not reuse an earlier authorization.
      return 0
    fi

    if [ -z "$jobs" ]; then
      # The current attempt may not have exposed its jobs yet.
      printf '%s\n' pending
      return
    fi
  done
  return 0
}

while true; do
  CURRENT_MAIN_SHA=$(gh api "repos/$REPO/git/ref/heads/main" --jq .object.sha)

  if [ "$CURRENT_MAIN_SHA" != "$MAIN_SHA" ]; then
    echo "Main changed during verification."
    exit 0
  fi

  RESULT=$(authorization_result)

  case "$RESULT" in
    success)
      ./scripts/authorize-main-pull-request.sh "$MAIN_SHA"
      exit 0
      ;;
    pending)
      sleep 2
      ;;
    *)
      echo "Main processing has not been authorized."
      exit 0
      ;;
  esac
done
