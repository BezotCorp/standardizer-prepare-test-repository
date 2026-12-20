#!/usr/bin/env bash
set -euo pipefail

REPO="${GITHUB_REPOSITORY}"
EXPECTED_MAIN_SHA="${1:?Expected main SHA is required}"

if [[ ! "$EXPECTED_MAIN_SHA" =~ ^[0-9a-f]{40}$ ]]; then
  echo "::error::Invalid expected main SHA."
  exit 2
fi

PR_NUMBER=$(gh api --paginate \
  "repos/$REPO/pulls?state=open&base=main" \
  --jq ".[] | select(.head.ref == \"dev\" and .head.repo.full_name == \"$REPO\") | .number")

if [ -z "$PR_NUMBER" ]; then
  echo "No open dev-to-main pull request."
  exit 0
fi

if [[ "$PR_NUMBER" == *$'\n'* ]]; then
  echo "::error::Multiple dev-to-main pull requests found."
  exit 1
fi

for _ in {1..30}; do
  PR=$(gh api "repos/$REPO/pulls/$PR_NUMBER")

  if ! jq -e --arg repo "$REPO" \
    '.state == "open" and .base.ref == "main" and .head.ref == "dev" and .head.repo.full_name == $repo' \
    <<< "$PR" >/dev/null; then
    echo "Pull request is no longer open."
    exit 0
  fi

  if [ "$(jq -r '.mergeable' <<< "$PR")" = "false" ]; then
    echo "Pull request cannot be merged."
    exit 0
  fi

  MERGE_SHA=$(jq -r '.merge_commit_sha // empty' <<< "$PR")
  HEAD_SHA=$(jq -r '.head.sha' <<< "$PR")
  MAIN_SHA=$(gh api "repos/$REPO/git/ref/heads/main" --jq .object.sha)

  if [ "$MAIN_SHA" != "$EXPECTED_MAIN_SHA" ]; then
    echo "Main changed since processing; no authorization issued."
    exit 0
  fi

  if [ -n "$MERGE_SHA" ] &&
     [ "$(jq -r '.mergeable' <<< "$PR")" = "true" ]; then

    PARENTS=$(gh api "repos/$REPO/git/commits/$MERGE_SHA" \
      --jq '[.parents[].sha] | join(" ")')

    if [ "$PARENTS" = "$MAIN_SHA $HEAD_SHA" ]; then
      break
    fi
  fi

  MERGE_SHA=""
  sleep 2
done

if [ -z "$MERGE_SHA" ]; then
  echo "::error::Current pull request merge commit is unavailable."
  exit 1
fi

LATEST_MAIN_SHA=$(gh api \
  "repos/$REPO/git/ref/heads/main" \
  --jq .object.sha)

if [ "$LATEST_MAIN_SHA" != "$EXPECTED_MAIN_SHA" ]; then
  echo "Main changed during authorization."
  exit 0
fi

gh api -X POST "repos/$REPO/statuses/$MERGE_SHA" \
  -f state=success \
  -f context=bot-agreed \
  -f description="Main processing completed" \
  --silent

echo "Pull request #$PR_NUMBER authorized at $MERGE_SHA."
