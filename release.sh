#!/usr/bin/env bash
set -Eeuo pipefail

# On Ubuntu cross-compile and package Windows GNU locally; on Windows use MSVC.
# Pushing v* triggers .github/workflows/windows-release.yml.

cd "$(dirname "$0")"
ROOT="$(pwd)"
TARGET="x86_64-pc-windows-msvc"
BRANCH="main"

log() { printf '\n==> %s\n' "$*"; }
fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }
trap 'printf "\nBuild failed at line %s (exit %s).\n" "$LINENO" "$?" >&2' ERR

# Optional explicit version: ./release.sh --v 1.0.11
REQUESTED_VERSION=""
while (($#)); do
  case "$1" in
    --v|--version)
      (($# >= 2)) || fail "Missing value after $1"
      REQUESTED_VERSION="$2"
      shift 2
      ;;
    -h|--help)
      echo "Usage: ./release.sh [--v MAJOR.MINOR.PATCH]"
      echo "Without --v, increment the PATCH version automatically on Ubuntu."
      exit 0
      ;;
    *) fail "Unknown argument: $1 (see --help)" ;;
  esac
done
if [[ -n "$REQUESTED_VERSION" ]]; then
  [[ "$REQUESTED_VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] ||
    fail "Invalid version '$REQUESTED_VERSION': expected MAJOR.MINOR.PATCH"
fi

# Increment PATCH on every local build (1.0.10 -> 1.0.11).
# Keep the version change in the working tree; do not push or tag automatically.
bump_version() {
  local current major minor patch next
  current="$(awk -F '"' '/^[[:space:]]*version[[:space:]]*=/ {print $2; exit}' Cargo.toml)"
  [[ "$current" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)$ ]] ||
    fail "Expected numeric MAJOR.MINOR.PATCH in Cargo.toml, got: $current"
  major="${BASH_REMATCH[1]}"
  minor="${BASH_REMATCH[2]}"
  patch="${BASH_REMATCH[3]}"
  next="$major.$minor.$((10#$patch + 1))"
  if [[ -n "$REQUESTED_VERSION" ]]; then
    next="$REQUESTED_VERSION"
  fi
  sed -i "0,/^version[[:space:]]*=/s/^version[[:space:]]*=.*/version = \"$next\"/" Cargo.toml
  VERSION="$next"
  TAG="v$VERSION"
  log "Build version: $current -> $VERSION (Cargo.toml)"
}

# Linux: cross-compile Windows GNU binaries locally, package using Linux tools.
if [[ "$(uname -s)" == "Linux" ]]; then
  for tool in git node npm cargo rustup x86_64-w64-mingw32-gcc x86_64-w64-mingw32-g++ zip makensis sha256sum; do
    command -v "$tool" >/dev/null 2>&1 || fail "Missing $tool. On Ubuntu: sudo apt install mingw-w64 nsis zip (plus Node.js 22+ and Rust)"
  done

  [[ "$(git branch --show-current)" == "$BRANCH" ]] || fail "Switch to $BRANCH"
  bump_version
  TARGET="x86_64-pc-windows-gnu"
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
  export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
  export CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++

  log "Install Rust cross-compilation target $TARGET"
  rustup target add "$TARGET"

  log "Build Nuxt frontend locally"
  (
    cd frontend
    if [[ -f package-lock.json ]]; then
      npm ci --no-audit --no-fund
    else
      npm install --no-audit --no-fund
    fi
    M4DASH_BASE_URL=/ npm run generate
  )
  [[ -f frontend/.output/public/index.html ]] || fail "Frontend output missing"
  mkdir -p assets/dist
  cp -R frontend/.output/public/. assets/dist/

  log "Cross-compile M4Dash.exe locally (Windows GNU target)"
  cargo build --release --target "$TARGET"
  EXE="target/$TARGET/release/M4Dash.exe"
  [[ -s "$EXE" ]] || fail "Windows executable missing: $EXE"

  log "Package Portable locally"
  STAGE="artifacts/M4Dash-Portable-$TAG-x64"
  ZIP="artifacts/M4Dash-Portable-$TAG-x64.zip"
  SETUP="artifacts/M4Dash-Setup-$VERSION-x64.exe"
  mkdir -p artifacts
  rm -rf "$STAGE"
  mkdir -p "$STAGE/assets/dist"
  cp "$EXE" "$STAGE/"
  cp assets/M4Dash.ico README_Portable.md assets/hardware-sensors.ps1 "$STAGE/"
  cp assets/vendor/LibreHardwareMonitorLib.dll assets/vendor/LICENSE-LibreHardwareMonitor.txt "$STAGE/"
  cp -R assets/icons "$STAGE/icons"
  cp -R assets/dist/. "$STAGE/assets/dist/"
  rm -f "$ZIP"
  (cd "$STAGE" && zip -qr "../$(basename "$ZIP")" .)

  log "Build Windows NSIS Setup locally"
  # NSIS script uses Windows-style paths; makensis for Linux supports these.
  makensis -INPUTCHARSET UTF8 -NOCD -DAPP_VERSION="$VERSION" installer/M4Dash.nsi
  [[ -s "$SETUP" ]] || fail "Setup missing: $SETUP"
  sha256sum "$SETUP" | sed "s|  artifacts/|  |" > "$SETUP.sha256"
  ls -lh "$EXE" "$ZIP" "$SETUP" "$SETUP.sha256"

  echo
  echo "Local Windows build complete on Ubuntu."
  echo "Note: Windows runtime behavior cannot be validated on Linux."
  echo "Files are in artifacts/. Cargo.toml was updated locally; no tags or releases were published."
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

if [[ -n "$REQUESTED_VERSION" ]]; then
  bump_version
else
  VERSION="$(awk -F '"' '/^[[:space:]]*version[[:space:]]*=/ {print $2; exit}' Cargo.toml)"
  [[ -n "$VERSION" ]] || fail "Cargo.toml package version not found"
  TAG="v$VERSION"
fi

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
