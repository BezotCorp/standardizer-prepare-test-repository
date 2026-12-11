#!/usr/bin/env bash
set -euo pipefail

HEAD_BRANCH="$1"
BASE_BRANCH="$2"
TITLE="$3"
MERGE_SUBJECT="$4"
REPO="${GITHUB_REPOSITORY}"

PR_NUMBER=$(gh pr list --repo "$REPO" \
  --head "$HEAD_BRANCH" --base "$BASE_BRANCH" --state open \
  --json number --jq '.[0].number // empty')

if [ -z "$PR_NUMBER" ]; then
  PR_URL=$(gh pr create --repo "$REPO" \
    --base "$BASE_BRANCH" --head "$HEAD_BRANCH" \
    --title "$TITLE" \
    --body "Automated — merges automatically once required checks pass.")

  PR_NUMBER=$(gh pr view --repo "$REPO" "$PR_URL" \
    --json number --jq .number)
else
  PR_URL=$(gh pr view --repo "$REPO" "$PR_NUMBER" \
    --json url --jq .url)
fi

echo "PR: $PR_URL"

MERGEABLE=$(gh pr view --repo "$REPO" "$PR_NUMBER" \
  --json mergeable --jq .mergeable)

if [ "$MERGEABLE" = "CONFLICTING" ]; then
  echo "::error::Merge conflict between $HEAD_BRANCH and $BASE_BRANCH — cannot auto-resolve, needs manual review."
  echo "Resolve manually: $PR_URL"
  exit 1
fi

if MERGE_OUTPUT=$(gh pr merge --repo "$REPO" "$PR_NUMBER" --merge \
  --subject "$MERGE_SUBJECT" \
  --auto 2>&1); then
  printf '%s\n' "$MERGE_OUTPUT"
else
  MERGE_STATUS=$?
  printf '%s\n' "$MERGE_OUTPUT" >&2

  if [[ "$MERGE_OUTPUT" == *"Pull request is in clean status"* &&
    "$MERGE_OUTPUT" == *"enablePullRequestAutoMerge"* ]]; then
    echo "PR is already mergeable — requesting normal merge."

    gh pr merge --repo "$REPO" "$PR_NUMBER" --merge \
      --subject "$MERGE_SUBJECT"
  else
    exit "$MERGE_STATUS"
  fi
fi

for _ in {1..40}; do
  STATE=$(gh pr view --repo "$REPO" "$PR_NUMBER" --json state --jq .state 2>/dev/null || echo "UNKNOWN")

  if [ "$STATE" = "MERGED" ]; then
    echo "Merged successfully into $BASE_BRANCH."
    exit 0
  fi

  CHECKS_STATE=$(gh pr checks --repo "$REPO" "$PR_NUMBER" --json bucket --jq 'if any(.[]; .bucket == "fail" or .bucket == "cancel") then "FAILED" else "PENDING" end' 2>/dev/null) || true

  if [ "$CHECKS_STATE" = "FAILED" ]; then
    echo "::error::CI failed on the PR — a real issue was introduced, needs manual review."
    echo "Review here: $PR_URL"
    exit 1
  fi

  sleep 30
done

echo "::error::PR did not merge within 20 minutes — needs manual review."
echo "Review here: $PR_URL"
exit 1
