#!/usr/bin/env bash
set -euo pipefail

REPO="${GITHUB_REPOSITORY}"
SOURCE_SHA="${GITHUB_SHA}"
VERSION="${1:?Expected version is required}"
RELEASE_BRANCH="release/pending"

main_sha() {
  gh api "repos/$REPO/git/ref/heads/main" --jq .object.sha
}

MAIN_SHA=$(main_sha)

if [ "$MAIN_SHA" = "$SOURCE_SHA" ]; then
  REFERENCES=$(gh api --paginate \
    "repos/$REPO/git/matching-refs/heads/$RELEASE_BRANCH" \
    --jq '.[].ref')

  if ! grep -Fxq "refs/heads/$RELEASE_BRANCH" <<< "$REFERENCES"; then
    ./scripts/create-branch.sh "$RELEASE_BRANCH" main
  fi

  git fetch origin "$RELEASE_BRANCH"
  git checkout -B "$RELEASE_BRANCH" FETCH_HEAD

  if [ "$(git rev-parse HEAD)" = "$SOURCE_SHA" ]; then
    ./scripts/run-semantic-release-version.sh "$VERSION"
  else
    if [ "$(git rev-list --parents -n 1 HEAD)" != "$(git rev-parse HEAD) $SOURCE_SHA" ] ||
       [ "$(git log -1 --format=%s)" != "chore: $VERSION" ] ||
       [ "$(./scripts/read-crate-version.sh standardizer-prepare-test-repository)" != "$VERSION" ] ||
       ! git diff --quiet "$SOURCE_SHA" HEAD -- . \
         ':(exclude)Cargo.toml' ':(exclude)Cargo.lock' ':(exclude)CHANGELOG.md'; then
      echo "::error::Existing release branch is not the expected version commit."
      exit 1
    fi

    echo "Resuming prepared version $VERSION."
  fi

  if [ "$(main_sha)" != "$SOURCE_SHA" ]; then
    echo "::error::Main changed before the release merge."
    exit 1
  fi

  ./scripts/open-and-wait-pr-merge.sh \
    "$RELEASE_BRANCH" main \
    "Release version bump" \
    "chore: release version bump"

  for ((attempt = 0; attempt <= 15; attempt++)); do
    if MAIN_SHA=$(main_sha) &&
       MERGE_SOURCE=$(./scripts/release-merge-source.sh "$MAIN_SHA") &&
       [ "$MERGE_SOURCE" = "$SOURCE_SHA" ]; then
      break
    fi

    MERGE_SOURCE=""

    if [ "$attempt" -lt 15 ]; then
      echo "Waiting for GitHub to expose the release merge."
      sleep 2
    fi
  done
else
  MERGE_SOURCE=$(./scripts/release-merge-source.sh "$MAIN_SHA")
fi

if [ "$MERGE_SOURCE" != "$SOURCE_SHA" ]; then
  echo "::error::Main does not contain the expected release merge."
  exit 1
fi

git fetch origin main
git checkout --detach "$MAIN_SHA"

if [ "$(./scripts/read-crate-version.sh standardizer-prepare-test-repository)" != "$VERSION" ]; then
  echo "::error::Merged release does not contain the expected version."
  exit 1
fi

{
  echo "has_new_version=true"
  echo "new_version=$VERSION"
  echo "merge_sha=$MAIN_SHA"
} >> "$GITHUB_OUTPUT"
