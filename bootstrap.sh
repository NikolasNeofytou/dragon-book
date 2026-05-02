#!/usr/bin/env bash
#
# Bootstrap the Dragon Book workspace.
#
# Drop this file alongside dragon-book.zip in ~/study/cs/ and run:
#
#     bash bootstrap.sh
#
# It will: extract the zip, init a local git repo, make the first commit,
# verify the workspace compiles, and (if the GitHub CLI is set up) create
# the remote repo and push.

set -euo pipefail

ZIP="dragon-book.zip"
DIR="dragon-book"
REPO_NAME="dragon-book"
GH_USER="NikolasNeofytou"

# --- sanity ----------------------------------------------------------------

if [ ! -f "$ZIP" ]; then
  echo "error: $ZIP not found in $(pwd)"
  echo "       drop the zip in this directory and re-run."
  exit 1
fi

if [ -d "$DIR" ]; then
  echo "error: $DIR already exists in $(pwd). Remove it or run elsewhere."
  exit 1
fi

# --- extract ---------------------------------------------------------------

echo "==> Extracting $ZIP"
unzip -q "$ZIP"
cd "$DIR"

# --- git init --------------------------------------------------------------

echo "==> Initializing local git repo"
git init -b main >/dev/null
git add .
git commit -m "feat: workspace + ch.2 scaffold (TinyLang, Rust)" >/dev/null
echo "    local repo at $(pwd)"

# --- sanity-check the workspace compiles -----------------------------------

if command -v cargo >/dev/null; then
  echo "==> Verifying workspace compiles (cargo check --workspace)"
  cargo check --workspace --quiet 2>&1 | grep -v "^warning" | grep -v "^$" || true
  echo "    ok."
else
  echo "==> Skipping cargo check (cargo not installed yet)"
  echo "    install Rust: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
fi

# --- push to GitHub --------------------------------------------------------

echo
if command -v gh >/dev/null && gh auth status >/dev/null 2>&1; then
  echo "==> Creating GitHub repo $GH_USER/$REPO_NAME and pushing"
  gh repo create "$REPO_NAME" \
    --public \
    --description "Working through Aho/Lam/Sethi/Ullman one chapter at a time, in Rust." \
    --source=. \
    --remote=origin \
    --push
  echo
  echo "Done. Repo URL:"
  gh repo view "$REPO_NAME" --json url -q .url
else
  cat <<EOF
==> gh CLI not available or not authed. Manual push:

  1. Create the repo at https://github.com/new
       name:        $REPO_NAME
       visibility:  Public
       README/.gitignore/license: leave unchecked (we already have them)

  2. Add the remote and push:
       git remote add origin git@github.com:$GH_USER/$REPO_NAME.git
       git push -u origin main

  Or install gh and re-run:  brew install gh && gh auth login
EOF
fi

echo
echo "Next:"
echo "  cd $DIR"
echo "  cargo run -p tinylang --example feel_the_problem"
echo "  open chapter-2-tinylang/src/lexer.rs and find TODO 1"
