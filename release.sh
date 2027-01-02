#!/usr/bin/env bash
set -Eeuo pipefail

# On Ubuntu cross-compile and package Windows GNU locally; on Windows use MSVC.
# Ubuntu: publish locally built release assets with gh; --local skips publication.

cd "$(dirname "$0")"
ROOT="$(pwd)"
TARGET="x86_64-pc-windows-msvc"
BRANCH="main"

log() { printf '\n==> %s\n' "$*"; }
fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }
trap 'printf "\nBuild failed at line %s (exit %s).\n" "$LINENO" "$?" >&2' ERR

# Optional explicit version: ./release.sh --v 1.0.11
REQUESTED_VERSION=""
LOCAL_ONLY=0
while (($#)); do
  case "$1" in
    --v|--version)
      (($# >= 2)) || fail "Missing value after $1"
      REQUESTED_VERSION="$2"
      shift 2
      ;;
    --local)
      LOCAL_ONLY=1
      shift
      ;;
    -h|--help)
      echo "Usage: ./release.sh [--v MAJOR.MINOR.PATCH] [--local]"
      echo "Without --v, increment the PATCH version automatically on Ubuntu."
      echo "Ubuntu publishes to GitHub Releases by default; --local skips publication."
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
# The version is committed and published only after a successful Ubuntu build.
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

# Remove only old M4Dash build packages, retaining the current version.
# Run after successful local packaging or GitHub publication.
cleanup_old_artifacts() {
  local file name
  [[ -d artifacts ]] || return 0
  log "Clean up old local M4Dash packages (keep $TAG)"
  shopt -s nullglob
  for file in artifacts/M4Dash-Setup-*-x64.exe artifacts/M4Dash-Setup-*-x64.exe.sha256 artifacts/M4Dash-Portable-v*-x64.zip artifacts/M4Dash-Portable-v*-x64; do
    name="${file##*/}"
    case "$name" in
      "M4Dash-Setup-$VERSION-x64.exe"|"M4Dash-Setup-$VERSION-x64.exe.sha256"|"M4Dash-Portable-$TAG-x64.zip"|"M4Dash-Portable-$TAG-x64")
        continue ;;
    esac
    if [[ -f "$file" || -d "$file" ]]; then
      rm -rf -- "$file"
      printf 'Removed: %s\\n' "$file"
    fi
  done
  shopt -u nullglob
}

# Linux: cross-compile Windows GNU binaries locally, package using Linux tools.
if [[ "$(uname -s)" == "Linux" ]]; then
  for tool in git node npm cargo rustup python3 x86_64-w64-mingw32-gcc x86_64-w64-mingw32-g++ zip unzip curl makensis sha256sum; do
    command -v "$tool" >/dev/null 2>&1 || fail "Missing $tool. On Ubuntu: sudo apt install mingw-w64 nsis zip (plus Node.js 22+ and Rust)"
  done
  SEVEN_ZIP="$(command -v 7z || command -v 7zz || command -v 7za || true)"
  [[ -n "$SEVEN_ZIP" ]] || fail "7-Zip is required to verify the Setup payload before publication"

  [[ "$(git branch --show-current)" == "$BRANCH" ]] || fail "Switch to $BRANCH"
  if [[ "$LOCAL_ONLY" -eq 0 ]]; then
    command -v gh >/dev/null 2>&1 || fail "GitHub CLI required: sudo apt install gh; then gh auth login (or use --local)"
    gh auth status >/dev/null 2>&1 || fail "Authenticate GitHub CLI with gh auth login (or use --local)"
    [[ -z "$(git status --porcelain --untracked-files=no -- release.sh)" ]] ||
      fail "release.sh has uncommitted changes; commit or stash them first"
    # Accept only version-only changes in Cargo.toml and Cargo.lock.
    # Validate the changed lines rather than rejecting harmless previous builds.
    if ! git diff --quiet -- Cargo.toml Cargo.lock; then
      if git diff --unified=0 -- Cargo.toml Cargo.lock | grep -E '^[+-][^+-]' | grep -Ev '^[+-]version = "[0-9]+[.][0-9]+[.][0-9]+"$' | grep -q .; then
        fail "Cargo metadata has non-version changes; commit or stash first"
      fi
      log "Previous local Cargo version changes detected; continuing"
    fi
    git fetch origin "$BRANCH" --tags
    [[ "$(git rev-parse HEAD)" == "$(git rev-parse "origin/$BRANCH")" ]] ||
      fail "Local main is not aligned with origin/main; pull or commit changes first"
  fi
  bump_version
  if [[ "$LOCAL_ONLY" -eq 0 ]]; then
    if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null || git ls-remote --exit-code --tags origin "refs/tags/$TAG" >/dev/null 2>&1; then
      fail "Tag $TAG already exists; choose a new version with --v or build automatically"
    fi
    if gh release view "$TAG" --repo themaltsev/M4Dash >/dev/null 2>&1; then
      fail "GitHub Release $TAG already exists; choose a new version"
    fi
  fi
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

  log "Retrieve official Microsoft WebView2Loader.dll (x64)"
  WEBVIEW2_NUGET_VERSION="$(tr -d '[:space:]' < scripts/webview2-loader.version)"
  [[ "$WEBVIEW2_NUGET_VERSION" =~ ^[0-9]+(\.[0-9]+){3}$ ]] || fail "Invalid WebView2 NuGet version: $WEBVIEW2_NUGET_VERSION"
  WEBVIEW2_TMP="$(mktemp -d)"
  trap 'rm -rf -- "${WEBVIEW2_TMP:-}"' EXIT
  curl --fail --location --silent --show-error --retry 3 \
    "https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/$WEBVIEW2_NUGET_VERSION/microsoft.web.webview2.$WEBVIEW2_NUGET_VERSION.nupkg" \
    -o "$WEBVIEW2_TMP/webview2.nupkg"
  unzip -p "$WEBVIEW2_TMP/webview2.nupkg" "runtimes/win-x64/native/WebView2Loader.dll" \
    > "$WEBVIEW2_TMP/WebView2Loader.dll"
  [[ -s "$WEBVIEW2_TMP/WebView2Loader.dll" ]] || fail "WebView2Loader.dll missing in official NuGet package"
  python3 - "$WEBVIEW2_TMP/WebView2Loader.dll" <<'PY' || fail "WebView2Loader.dll is not a valid PE32+ x86-64 DLL"
import os
import struct
import sys

path = sys.argv[1]
if os.path.getsize(path) == 0:
    raise SystemExit("empty DLL")
with open(path, "rb") as dll:
    if dll.read(2) != b"MZ":
        raise SystemExit("missing DOS header")
    dll.seek(0x3C)
    pe_offset = struct.unpack("<I", dll.read(4))[0]
    if pe_offset + 26 > os.path.getsize(path):
        raise SystemExit("truncated PE header")
    dll.seek(pe_offset)
    if dll.read(4) != b"PE\0\0":
        raise SystemExit("missing PE signature")
    machine = struct.unpack("<H", dll.read(2))[0]
    dll.seek(pe_offset + 24)
    optional_magic = struct.unpack("<H", dll.read(2))[0]
if machine != 0x8664 or optional_magic != 0x20B:
    raise SystemExit(f"wrong PE architecture: machine=0x{machine:04x}, optional=0x{optional_magic:04x}")
PY

  log "Package Portable locally"
  STAGE="artifacts/M4Dash-Portable-$TAG-x64"
  ZIP="artifacts/M4Dash-Portable-$TAG-x64.zip"
  SETUP="artifacts/M4Dash-Setup-$VERSION-x64.exe"
  mkdir -p artifacts
  rm -rf "$STAGE"
  mkdir -p "$STAGE/assets/dist"
  cp "$EXE" "$STAGE/"
  cp "$WEBVIEW2_TMP/WebView2Loader.dll" "$STAGE/"
  cp assets/M4Dash.ico README_Portable.md assets/hardware-sensors.ps1 scripts/stop-sensor-provider.ps1 "$STAGE/"
  cp assets/vendor/LibreHardwareMonitorLib.dll assets/vendor/LICENSE-LibreHardwareMonitor.txt "$STAGE/"
  cp -R assets/icons "$STAGE/icons"
  cp -R assets/dist/. "$STAGE/assets/dist/"
  rm -f "$ZIP"
  (cd "$STAGE" && zip -qr "../$(basename "$ZIP")" .)
  unzip -tqq "$ZIP" || fail "Portable ZIP is corrupt"
  ZIP_ENTRIES="$(unzip -Z1 "$ZIP")" || fail "Could not inspect Portable ZIP contents"
  if ! grep -Fxq 'WebView2Loader.dll' <<< "$ZIP_ENTRIES"; then
    fail "WebView2Loader.dll is missing from Portable ZIP"
  fi
  unzip -p "$ZIP" WebView2Loader.dll > "$WEBVIEW2_TMP/portable-WebView2Loader.dll"
  [[ -s "$WEBVIEW2_TMP/portable-WebView2Loader.dll" ]] || fail "Portable ZIP contains an empty WebView2Loader.dll"
  cmp -s "$WEBVIEW2_TMP/WebView2Loader.dll" "$WEBVIEW2_TMP/portable-WebView2Loader.dll" ||
    fail "Portable ZIP WebView2Loader.dll does not match the official NuGet DLL"

  log "Build Windows NSIS Setup locally"
  # NSIS script uses Windows-style paths; makensis for Linux supports these.
  makensis -INPUTCHARSET UTF8 -NOCD -DAPP_VERSION="$VERSION" installer/M4Dash.nsi
  [[ -s "$SETUP" ]] || fail "Setup missing: $SETUP"
  "$SEVEN_ZIP" x -so "$SETUP" WebView2Loader.dll > "$WEBVIEW2_TMP/setup-WebView2Loader.dll" 2>/dev/null ||
    fail "Could not inspect WebView2Loader.dll in NSIS Setup"
  [[ -s "$WEBVIEW2_TMP/setup-WebView2Loader.dll" ]] || fail "WebView2Loader.dll is missing from NSIS Setup"
  cmp -s "$WEBVIEW2_TMP/WebView2Loader.dll" "$WEBVIEW2_TMP/setup-WebView2Loader.dll" ||
    fail "NSIS Setup WebView2Loader.dll does not match the official NuGet DLL"
  sha256sum "$SETUP" | sed "s|  artifacts/|  |" > "$SETUP.sha256"
  (cd artifacts && sha256sum -c "$(basename "$SETUP.sha256")" >/dev/null) || fail "Setup SHA-256 verification failed"
  PORTABLE_SHA256="$(sha256sum "$ZIP" | awk '{print $1}')"
  [[ "$PORTABLE_SHA256" =~ ^[0-9a-f]{64}$ ]] || fail "Portable ZIP SHA-256 calculation failed"
  ls -lh "$EXE" "$STAGE/WebView2Loader.dll" "$ZIP" "$SETUP" "$SETUP.sha256"

  echo
  echo "Local Windows build complete on Ubuntu."
  echo "Note: Windows runtime behavior cannot be validated on Linux."
  if [[ "$LOCAL_ONLY" -eq 1 ]]; then
    cleanup_old_artifacts
    echo "Files are in artifacts/. No tags or releases were published (--local)."
    exit 0
  fi

  log "Commit version $VERSION and push main"
  # Stage only version metadata, never generated frontend files.
  git add -- Cargo.toml
  if [[ -f Cargo.lock ]]; then
    git add -- Cargo.lock
  fi
  if git diff --cached --quiet; then
    fail "No version metadata changes to commit; refusing to publish without a version commit"
  fi
  git commit -m "chore(release): $TAG"
  git push origin "$BRANCH" || fail "Could not push main; no release tag created"

  log "Create and push release tag $TAG"
  git tag -a "$TAG" -m "M4Dash $TAG"
  git push origin "$TAG" || fail "Could not push tag $TAG"

  log "Publish locally built Windows artifacts to GitHub Releases"
  gh release create "$TAG" "$SETUP" "$ZIP" "$SETUP.sha256" \
    --repo themaltsev/M4Dash \
    --title "M4Dash $TAG" \
    --generate-notes \
    --verify-tag || fail "GitHub release upload failed; retry with: gh release create $TAG artifacts/M4Dash-Setup-$VERSION-x64.exe artifacts/M4Dash-Portable-$TAG-x64.zip artifacts/M4Dash-Setup-$VERSION-x64.exe.sha256 --repo themaltsev/M4Dash --title 'M4Dash $TAG' --generate-notes --verify-tag"

  cleanup_old_artifacts
  echo "Published: https://github.com/themaltsev/M4Dash/releases/tag/$TAG"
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
