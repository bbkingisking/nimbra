#!/usr/bin/env bash
set -euo pipefail
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
[[ "$CANDIDATE" =~ ^[a-f0-9]{40}$ && "$BASE" =~ ^[a-f0-9]{40}$ && "$UPSTREAM" =~ ^[a-f0-9]{40}$ ]]
tag=linux-v$VERSION
tarball="packages/nimbra-$VERSION-linux-aarch64.tar.gz"
rpm="packages/nimbra-$VERSION-1.aarch64.rpm"
test -f "$tarball" && test -f "$rpm"
test "$(find packages -type f | wc -l)" -eq 2
read -r live _ < <(git ls-remote origin refs/heads/visconde/arm64-build)
test "$live" = "$BASE" || test "$live" = "$CANDIDATE"
 test "$(gh api "repos/$GH_REPO/releases/latest" --jq .tag_name)" = "$PREVIOUS"
existing=$(git ls-remote origin "refs/tags/$tag")
if [ -n "$existing" ]; then
  test "${existing%%[[:space:]]*}" = "$CANDIDATE"
else
  gh api --method POST "repos/$GH_REPO/git/refs" -f "ref=refs/tags/$tag" -f "sha=$CANDIDATE"
fi
if gh release view "$tag" --json isDraft --jq .isDraft > draft-state; then
  test "$(cat draft-state)" = true
else
  gh release create "$tag" --verify-tag --draft --title "Nimbra $VERSION for Linux ARM64" \
    --notes "Merged upstream desktop ${UPSTREAM:0:12}. Use the ARM64 tarball for this fork's in-app updates; the Fedora ARM64 RPM is a manual install. Corresponding source and build instructions: https://github.com/$GH_REPO/tree/$tag (see FORK-SOURCE.md for exact dependency sources and patches). Source archive: https://github.com/$GH_REPO/archive/refs/tags/$tag.tar.gz ." \
    "$tarball" "$rpm"
fi
url=$(gh release view "$tag" --json apiUrl --jq .apiUrl)
gh api "$url" > draft.json
jq -e '.draft == true and .prerelease == false and (.assets | length) == 2' draft.json
for file in "$tarball" "$rpm"; do
  digest=$(sha256sum < "$file")
  jq -e --arg name "${file##*/}" --arg digest "sha256:${digest%% *}" \
    '.assets | any(.name == $name and .state == "uploaded" and .digest == $digest)' draft.json
done
# Only a tested, verified candidate can fast-forward the release branch.
git fetch --no-tags origin "$CANDIDATE"
git merge-base --is-ancestor "$BASE" "$CANDIDATE"
git push origin "$CANDIDATE:refs/heads/visconde/arm64-build"
gh release edit "$tag" --draft=false --latest
gh api "repos/$GH_REPO/releases/latest" |
  jq -e --arg tag "$tag" '.tag_name == $tag and (.draft or .prerelease | not)'
