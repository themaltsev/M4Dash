#!/usr/bin/env bash
set -Eeuo pipefail

# On Ubuntu/Linux publish a tag for Windows GitHub Actions; on Windows build locally.
# Pushing v* triggers .github/workflows/windows-release.yml.

cd "$(dirname "$0")"
ROOT="$(pwd)"
TARGET="x86_64-pc-windows-msvc"
BRANCH="main"

log() { printf '\n==> %s\n' "$*"; }
fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }
trap 'printf "\nBuild failed at line %s (exit %s).\n" "$LINENO" "$?" >&2' ERR

# Linux hosts publish a version tag; the existing Windows GitHub Actions
# workflow performs the actual MSVC build, packaging, and Release upload.
if [[ "$(uname -s)" == "Linux" ]]; then
  command -v git >/dev/null 2>&1 || fail "Git is required"
  [[ "$(git branch --show-current)" == "$BRANCH" ]] || fail "Switch to $BRANCH first"
  [[ -z "$(git status --porcelain)" ]] ||
    fail "Working tree is not clean. Commit or stash changes first."

  log "Update source and tags"
  git pull --ff-only origin "$BRANCH"
  git fetch origin --tags

  VERSION="$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\\([^"]*\\)".*/\\1/p' Cargo.toml | head -n 1)"
  [[ -n "$VERSION" ]] || fail "Cargo.toml package version not found"
  TAG="v$VERSION"

  if git show-ref --verify --quiet "refs/tags/$TAG" ||
     git ls-remote --exit-code --tags origin "refs/tags/$TAG" >/dev/null 2>&1; then
    fail "$TAG already exists. Increase the Cargo.toml version and commit it."
  fi

  echo
  echo "Host: Ubuntu/Linux"
  echo "Version: $TAG"
  echo "Build: GitHub Actions windows-latest (Setup.exe + Portable.zip)"
  printf 'Publish %s and start Windows release build? [y/N] ' "$TAG"
  read -r confirm
  if [[ "$confirm" != "y" && "$confirm" != "Y" ]]; then
    echo "Cancelled; no tag pushed."
    exit 0
  fi

  git fetch origin "$BRANCH"
  [[ "$(git rev-parse HEAD)" == "$(git rev-parse "origin/$BRANCH")" ]] ||
    fail "origin/$BRANCH changed. Pull and retry."

  log "Create and push $TAG"
  git tag -a "$TAG" -m "M4Dash $TAG"
  git push origin "$TAG"

  echo
  echo "Windows release build started:"
  echo "https://github.com/themaltsev/M4Dash/actions/workflows/windows-release.yml"
  echo "Published files will appear at:"
  echo "https://github.com/themaltsev/M4Dash/releases/tag/$TAG"
  exit 0
fi

# Windows: build locally, then optionally publish the tag.
for tool in git node npm cargo rustup; do
  command -v "$tool" >/dev/null 2>&1 || fail "$tool is required"
done

if command -v pwsh.exe >/dev/null 2>&1; then
  PS="pwsh.exe"
elif command -v powershell.exe >/dev/null 2>&1; then
  PS="powershell.exe"
elif command -v pwsh >/dev/null 2>&1; then
  PS="pwsh"
else
  fail "PowerShell is required"
fi

[[ "$(git branch --show-current)" == "$BRANCH" ]] || fail "Switch to $BRANCH first"
[[ -z "$(git status --porcelain --untracked-files=no)" ]] ||
  fail "Commit or stash tracked changes before building"

log "Pull latest source"
git pull --ff-only origin "$BRANCH"
git fetch origin --tags

VERSION="$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"
[[ -n "$VERSION" ]] || fail "Cargo.toml package version not found"
TAG="v$VERSION"

if git show-ref --verify --quiet "refs/tags/$TAG"; then
  fail "$TAG already exists. Bump Cargo.toml version and commit it first."
fi

log "Check Windows Rust target"
rustup target add "$TARGET"

log "Install frontend dependencies"
(
  cd frontend
  if [[ -f package-lock.json ]]; then
    npm ci --no-audit --no-fund
  else
    npm install --no-audit --no-fund
  fi
  log "Generate Nuxt frontend"
  M4DASH_BASE_URL=/ npm run generate
)

[[ -f frontend/.output/public/index.html ]] ||
  fail "Nuxt output frontend/.output/public/index.html missing"
mkdir -p assets/dist
# Preserve any unrelated files in assets/dist while replacing generated output.
cp -R frontend/.output/public/. assets/dist/

log "Run Rust tests"
cargo test --target "$TARGET"

log "Compile Windows Release"
cargo build --release --target "$TARGET"

log "Package Setup and Portable with NSIS"
"$PS" -NoProfile -ExecutionPolicy Bypass -File \
  "$(cygpath -w "$ROOT/scripts/build-windows-setup.ps1")" \
  -Configuration release -TargetTriple "$TARGET"

SETUP="artifacts/M4Dash-Setup-$VERSION-x64.exe"
PORTABLE="artifacts/M4Dash-Portable-v$VERSION-x64.zip"
[[ -s "$SETUP" && -s "$PORTABLE" ]] ||
  fail "Expected Setup and Portable packages were not created"

log "Local packages ready"
ls -lh "$SETUP" "$PORTABLE"

printf '\nPublish %s to GitHub? This pushes a tag and triggers GitHub Actions. [y/N] ' "$TAG"
read -r confirm
if [[ "$confirm" != "y" && "$confirm" != "Y" ]]; then
  echo "Local build complete; nothing published."
  exit 0
fi

# Ensure the tag points to the commit currently on origin/main.
git fetch origin "$BRANCH"
[[ "$(git rev-parse HEAD)" == "$(git rev-parse "origin/$BRANCH")" ]] ||
  fail "origin/$BRANCH changed. Pull and rebuild before publishing."

log "Publish tag $TAG"
git tag -a "$TAG" -m "M4Dash $TAG"
git push origin "$TAG"

printf '\nRelease workflow: https://github.com/themaltsev/M4Dash/actions\n'
printf 'Releases: https://github.com/themaltsev/M4Dash/releases\n'
