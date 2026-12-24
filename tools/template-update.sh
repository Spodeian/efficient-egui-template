#!/usr/bin/env bash
# Replays what changed in the template since this project was generated (ecosystem plan §11.2).
#   bash tools/template-update.sh [--to <ref>] [--from <commit>] [--template <url|path>] [-d name=value]
# Needs git and cargo-generate. The changes are left staged for review; where the project and the
# template changed the same lines, the files hold conflict markers and the script exits with 1.
# `--to` defaults to the template's default branch. `-d` answers a question added since.
set -euo pipefail

die() { echo "template-update: $*" >&2; exit 1; }
to='' from='' url='' defines=()
while [ $# -gt 0 ]; do
  [ $# -ge 2 ] || die "$1 needs a value"
  case $1 in
    --to) to=$2 ;;
    --from) from=$2 ;;
    --template) url=$2 ;;
    -d) defines+=(-d "$2") ;;
    *) die "unknown option $1" ;;
  esac
  shift 2
done

cd "$(git rev-parse --show-toplevel)"
[ -f .template.toml ] || die "no .template.toml here"
[ -z "$(git status --porcelain)" ] || die "commit or stash your changes first"
command -v cargo-generate >/dev/null || die "install cargo-generate first"
field() { tr -d '\r' <.template.toml | sed -n "s/^$1 = \"\(.*\)\"\$/\1/p" | head -n 1; }
source=$(field template)
url=${url:-$source}
from=${from:-$(field commit)}
name=$(field name)
# The generator writes the authors into files, so regenerate as whoever generated the project.
# A literal TOML string, as a name may hold quotes.
authors=$(tr -d '\r' <.template.toml | sed -n "s/^authors = '''\(.*\)'''\$/\1/p")
if [ -n "$authors" ]; then
  export CARGO_NAME=${authors%% <*}
  case $authors in *'<'*) email=${authors##*<}; export CARGO_EMAIL=${email%>} ;; esac
fi

project=$PWD
gitdir=$(git rev-parse --absolute-git-dir)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git clone -q "$url" "$work/template"
template() { git -C "$work/template" "$@"; }
resolve() { template rev-parse -q --verify "origin/$1^{commit}" || template rev-parse -q --verify "$1^{commit}"; }
to=$(if [ -n "$to" ]; then resolve "$to"; else template rev-parse HEAD; fi) || die "no such ref: $to"

# Generates a template commit with the recorded answers, and prints its tree, which is stored in the
# project's repository. `.template.toml` is left out of the tree and kept beside it.
generate() { # commit
  local out="$work/$1"
  template checkout -qf --detach "$1"
  template clean -qfdx
  # Run from outside the template: cargo-generate deletes hook files relative to the current folder.
  (cd "$work" && cargo generate --path "$work/template" --name "$name" --destination "$work" \
    --silent --force --vcs none --values-file "$project/.template.toml" \
    ${defines[@]+"${defines[@]}"}) >"$work/log" 2>&1 || return 1
  mv "$work/$name" "$out" || return 1
  # `&&`, as `set -e` is off where the caller handles a failure.
  (
    export GIT_INDEX_FILE="$work/index-$1"
    git -C "$out" --git-dir="$gitdir" --work-tree="$out" add -A &&
      git --git-dir="$gitdir" update-index --force-remove .template.toml &&
      git --git-dir="$gitdir" write-tree
  )
}
# The contents of a tree, without what a project adds before its first commit.
contents() { git ls-tree -r "$1" | cut -d' ' -f3- | grep -vE $'(^|[\t/])Cargo\\.lock$|\t\\.template\\.toml$'; }

# The commit is not known to cargo-generate, so the first update finds it: the newest template commit
# that gives exactly the files the project was first committed with.
if [ -z "$from" ]; then
  added=$(git log --diff-filter=A --format=%H -- .template.toml | tail -n 1)
  [ -n "$added" ] || die "commit .template.toml first"
  want=$(contents "$added")
  when=$(git log -1 --format=%ct "$added")
  echo "template-update: finding the commit this project was generated from"
  for commit in $(template rev-list --all --date-order --until="$when") \
    $(template rev-list --all --date-order --reverse --since="$((when + 1))"); do
    template cat-file -e "$commit:.template.toml" 2>/dev/null || continue
    tree=$(generate "$commit") || continue
    if [ "$(contents "$tree")" = "$want" ]; then
      from=$commit
      break
    fi
  done
  [ -n "$from" ] || die "no template commit gives this project's first files (were they edited before \
the first commit?): pass --from <commit>"
fi
from=$(resolve "$from") || die "the template has no commit $from"
[ "$from" != "$to" ] || { echo "template-update: already up to date"; exit 0; }
! template merge-base --is-ancestor "$to" "$from" || die "$to is older than what this project has"

# A three-way merge in the project's own repository: the old output is the base.
tree_of() {
  if [ -d "$work/$1" ]; then
    (export GIT_INDEX_FILE="$work/index-$1"; git write-tree)
  else
    generate "$1" || { cat "$work/log" >&2; die "could not generate template commit $1"; }
  fi
}
old=$(tree_of "$from")
new=$(tree_of "$to")
commit_tree() {
  GIT_AUTHOR_NAME=template GIT_AUTHOR_EMAIL=template@localhost \
    GIT_COMMITTER_NAME=template GIT_COMMITTER_EMAIL=template@localhost git commit-tree "$@"
}
base=$(commit_tree "$old" -m "template $from")
change=$(commit_tree "$new" -p "$base" -m "template $to")
conflicts=''
if ! git cherry-pick -n "$change" >"$work/log" 2>&1; then
  conflicts=$(git diff --name-only --diff-filter=U)
  [ -n "$conflicts" ] || { cat "$work/log" >&2; die "could not apply the template's changes"; }
fi
# The new output's record holds any question added since. Where the project takes updates from
# (a fork, say) stays as it was.
sed -e "s/^commit = \".*\"/commit = \"$to\"/" -e "s|^template = \".*\"|template = \"$source\"|" \
  "$work/$to/.template.toml" >.template.toml
git add .template.toml
if [ -n "$conflicts" ]; then
  echo "template-update: resolve the conflicts, then commit:" >&2
  echo "$conflicts" >&2
  exit 1
fi
echo "template-update: updated to $to; review with git diff --cached, then commit"
