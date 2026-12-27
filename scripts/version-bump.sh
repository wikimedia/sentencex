#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: $0 <version>"
    echo "  e.g. $0 1.0.37  (or v1.0.37)"
    exit 1
}

[[ $# -ne 1 ]] && usage

# Strip optional leading 'v' so release tags (e.g. v1.0.37) work directly.
VERSION="${1#v}"

# Validate version format (digits and dots only)
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
    echo "Invalid version: $1 (expected X.Y.Z or vX.Y.Z)"
    exit 1
}

ROOT="$(cd "$(dirname "$0")/.." && pwd)"

sed_inplace() {
    local expr="$1"
    local file="$2"
    if [[ "$(uname -s)" == "Darwin" ]]; then
        sed -i '' "$expr" "$file"
    else
        sed -i "$expr" "$file"
    fi
}

OLD_VER="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
OLD_NODE_VER="$(sed -n 's/^[[:space:]]*"version": "\([^"]*\)".*/\1/p' "$ROOT/bindings/nodejs/package.json" | head -1)"

echo "Bumping all packages: $OLD_VER -> $VERSION"

# Cargo manifests and pyproject.toml use `version = "X.Y.Z"`
TOML_FILES=(
    "$ROOT/Cargo.toml"
    "$ROOT/bindings/python/Cargo.toml"
    "$ROOT/bindings/python/pyproject.toml"
    "$ROOT/bindings/wasm/Cargo.toml"
    "$ROOT/bindings/dotnet/Cargo.toml"
    "$ROOT/bindings/nodejs/Cargo.toml"
)

for f in "${TOML_FILES[@]}"; do
    sed_inplace "s/^version = \"[^\"]*\"/version = \"$VERSION\"/" "$f"
    echo "  updated $f"
done

# Node.js package manifests
JSON_FILES=(
    "$ROOT/bindings/nodejs/package.json"
    "$ROOT/bindings/nodejs/pkgs/sentencex-darwin-arm64/package.json"
    "$ROOT/bindings/nodejs/pkgs/sentencex-darwin-x64/package.json"
    "$ROOT/bindings/nodejs/pkgs/sentencex-linux-arm64/package.json"
    "$ROOT/bindings/nodejs/pkgs/sentencex-linux-x64/package.json"
    "$ROOT/bindings/nodejs/pkgs/sentencex-win32-x64/package.json"
)

for f in "${JSON_FILES[@]}"; do
    sed_inplace "s/\"version\": \"[^\"]*\"/\"version\": \"$VERSION\"/" "$f"
    echo "  updated $f"
done

# Update only the workspace package versions in package-lock.json
sed_inplace "s/\"version\": \"$OLD_NODE_VER\"/\"version\": \"$VERSION\"/g" "$ROOT/bindings/nodejs/package-lock.json"
echo "  updated $ROOT/bindings/nodejs/package-lock.json"

# Update .NET project version
CSPROJ="$ROOT/bindings/dotnet/Sentencex/Sentencex.csproj"
sed_inplace "s|<Version>[^<]*</Version>|<Version>$VERSION</Version>|" "$CSPROJ"
echo "  updated $CSPROJ"

# Regenerate Cargo.lock
echo "Running cargo update --workspace..."
(cd "$ROOT" && cargo update --workspace --quiet 2>&1 | grep -v "^$" || true)

echo "Done. Verify changes with: git diff"
echo "Remember to update CHANGELOG.md before committing."
echo "To create a GitHub release, run:"
echo "git push"
echo "gh release create v${VERSION} -t \"Version ${VERSION}\" --generate-notes"
