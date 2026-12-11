#!/usr/bin/env bash
set -euo pipefail

REPO="${GITHUB_REPOSITORY}"

MAIN_SHA=$(gh api \
  "repos/$REPO/git/ref/heads/main" \
  --jq .object.sha)

PROCESSING_SHA="$MAIN_SHA"

COMMIT_MESSAGE=$(gh api \
  "repos/$REPO/git/commits/$MAIN_SHA" \
  --jq .message)

if [ "${COMMIT_MESSAGE%%$'\n'*}" = "chore: release version bump" ]; then
  PROCESSING_SHA=$(gh api \
    "repos/$REPO/git/commits/$MAIN_SHA" \
    --jq '.parents[0].sha')
fi

RUN_ID=$(gh api \
  "repos/$REPO/actions/workflows/global-orchestrator.yml/runs?branch=main&event=push&head_sha=$PROCESSING_SHA&per_page=1" \
  --jq '.workflow_runs[0].id // empty')

if [ -z "$RUN_ID" ]; then
  echo "No main processing run found."
  exit 0
fi

RESULT=$(gh api --paginate \
  "repos/$REPO/actions/runs/$RUN_ID/jobs?filter=latest&per_page=100" \
  --jq '.jobs[] | select(.name == "main / authorize / authorization") | .conclusion // "pending"')

if [ "$RESULT" != "success" ]; then
  echo "Main processing has not been authorized."
  exit 0
fi

CURRENT_MAIN_SHA=$(gh api \
  "repos/$REPO/git/ref/heads/main" \
  --jq .object.sha)

if [ "$CURRENT_MAIN_SHA" != "$MAIN_SHA" ]; then
  echo "Main changed during verification."
  exit 0
fi

./scripts/authorize-main-pull-request.sh
