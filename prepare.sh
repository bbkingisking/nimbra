#!/usr/bin/env bash
set -euo pipefail
version_regex='^[0-9]+\.[0-9]+\.[0-9]+$'
sha_regex='^[0-9a-f]{40}$'
base_branch=visconde/arm64-build
git config user.name 'github-actions[bot]'
git config user.email '41898282+github-actions[bot]@users.noreply.github.com'
git config core.hooksPath /dev/null
git config commit.gpgsign false
git fetch --no-tags origin "refs/heads/$base_branch:refs/remotes/origin/$base_branch"
base=$(git rev-parse "refs/remotes/origin/$base_branch")
latest=$(gh api "repos/$GH_REPO/releases/latest" --jq .tag_name)
previous=${latest#linux-v}
[[ "$previous" =~ $version_regex && "$latest" == linux-v* ]]
git fetch --no-tags origin "refs/tags/$latest:refs/tags/$latest"
test "$(git rev-parse "$latest^{commit}")" = "$base"
upstream=$(jq -er .upstream "$REQUEST_FILE")
resolved=$(jq -r '.resolved // ""' "$REQUEST_FILE")
if [ "$upstream" = validate ]; then
  printf '%s\n' 'Dry run: current public tag and release branch match. No writes.'
  exit 0
fi
[[ "$upstream" =~ $sha_regex ]]
git -c http.https://github.com/.extraheader= fetch --no-tags https://github.com/nimbra-mail/desktop.git 'refs/heads/main:refs/remotes/upstream/main'
git merge-base --is-ancestor "$upstream" refs/remotes/upstream/main
if git merge-base --is-ancestor "$upstream" "$base"; then
  echo 'Upstream commit is already in the released branch.'
  exit 0
fi
stamp=$(git show -s --format=%cI "$upstream")
export GIT_AUTHOR_DATE="$stamp" GIT_COMMITTER_DATE="$stamp"
git switch --detach "$base"
if [ -n "$resolved" ]; then
  [[ "$resolved" =~ $sha_regex ]]
  git fetch --no-tags origin "$resolved"
  test "$(git rev-parse FETCH_HEAD)" = "$resolved"
  git merge-base --is-ancestor "$base" "$resolved"
  git merge-base --is-ancestor "$upstream" "$resolved"
  git diff --exit-code "$base" "$resolved" -- .github
  git switch --detach "$resolved"
else
  git merge --no-ff --no-commit "$upstream" || test -f "$(git rev-parse --git-path MERGE_HEAD)"
  # Preserve the fork's workflow and automation configuration instead of importing upstream workflows.
  git restore --source="$base" --staged --worktree -- .github
  if test -n "$(git ls-files -u)"; then
    echo '::error::Upstream merge needs a manual resolution; no release was attempted.'
    git diff --name-only --diff-filter=U
    exit 1
  fi
  git commit -m "Merge upstream desktop ${upstream:0:12}"
fi
git diff --exit-code "$base" HEAD -- .github
# If upstream changes the fork's two core dependency entries, require review, even on a clean merge.
core() { git show "$1:Cargo.toml" | grep '^nimbra-core ='; }
if [ -z "$resolved" ] && [ "$(core "$base")" != "$(core HEAD)" ]; then
  echo '::error::The fork core pin changed; review compatibility before releasing.'
  exit 1
fi
git grep -F 'https://api.github.com/repos/bbkingisking/nimbra/releases/latest' HEAD -- src/update.rs
git grep -F 'NIMBRA_FORK_UPDATES' HEAD -- src/update.rs
export PREVIOUS_VERSION="$previous"
python3 - <<'PY'
import os, re, tomllib
from pathlib import Path
def num(value):
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", value):
        raise SystemExit("Package version is not a stable numeric version.")
    return tuple(map(int, value.split(".")))
cargo = Path("Cargo.toml")
lock = Path("Cargo.lock")
orig = cargo.read_text()
old = tomllib.loads(orig)["package"]["version"]
previous = num(os.environ["PREVIOUS_VERSION"])
new = max(num(old), (*previous[:2], previous[2]+1))
version = ".".join(map(str,new))
with open(os.environ["GITHUB_OUTPUT"], "a") as out:
    print("version="+version, file=out)
if old != version:
    fixed, n = re.subn(r'^version = "' + re.escape(old) + r'"$', 'version = "'+version+'"', orig, count=1, flags=re.M)
    assert n == 1 and tomllib.loads(fixed)["package"]["version"] == version
    text, n = re.subn(r'(\[\[package\]\]\nname = "nimbra"\nversion = ")'+re.escape(old)+r'(")', r'\g<1>'+version+r'\2', lock.read_text())
    assert n == 1
    cargo.write_text(fixed)
    lock.write_text(text)
PY
git add Cargo.toml Cargo.lock
if ! git diff --cached --quiet; then git commit -m 'Bump Nimbra fork release version'; fi
git diff --check "$base" HEAD -- . ':(exclude)patches/*.patch'
sha=$(git rev-parse HEAD)
candidate="visconde/arm64-candidate-${upstream:0:12}-${base:0:12}-${sha:0:12}"
git push origin "$sha:refs/heads/$candidate"
{
 echo "ready=true"
 echo "sha=$sha"
 echo "base=$base"
 echo "previous=$latest"
 echo "upstream=$upstream"
} >> "$GITHUB_OUTPUT"
