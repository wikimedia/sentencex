use std::fs;
use std::path::Path;

fn extract_toml_package_version(content: &str) -> Option<&str> {
    let mut in_header_section = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_header_section = trimmed == "[package]" || trimmed == "[project]";
            continue;
        }
        if in_header_section && let Some(rest) = trimmed.strip_prefix("version") {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('=') {
                let rest = rest.trim();
                if let Some(version) = rest.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                    return Some(version);
                }
            }
        }
    }
    None
}

fn extract_json_versions(content: &str) -> Vec<&str> {
    content
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            let rest = trimmed.strip_prefix("\"version\"")?;
            let rest = rest.trim_start().strip_prefix(':')?;
            let rest = rest.trim_start().trim_end_matches(',').trim();
            rest.strip_prefix('"')?.strip_suffix('"')
        })
        .collect()
}

fn extract_csproj_version(content: &str) -> Option<&str> {
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed
            .strip_prefix("<Version>")
            .and_then(|s| s.strip_suffix("</Version>"))
        {
            return Some(rest.trim());
        }
    }
    None
}

// Regression test for https://github.com/wikimedia/sentencex/issues/34.
#[test]
fn test_main_and_binding_versions_are_synced() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let expected = env!("CARGO_PKG_VERSION");

    // Packaged `.crate` archives exclude `bindings/*`; skip binding checks in that case.
    let bindings_dir = manifest_dir.join("bindings");
    if !bindings_dir.exists() {
        return;
    }

    let root_cargo = fs::read_to_string(manifest_dir.join("Cargo.toml")).unwrap();
    assert_eq!(
        extract_toml_package_version(&root_cargo),
        Some(expected),
        "Cargo.toml version mismatch"
    );

    for rel_path in [
        "bindings/python/Cargo.toml",
        "bindings/python/pyproject.toml",
        "bindings/nodejs/Cargo.toml",
        "bindings/wasm/Cargo.toml",
        "bindings/dotnet/Cargo.toml",
    ] {
        let content = fs::read_to_string(manifest_dir.join(rel_path)).unwrap();
        assert_eq!(
            extract_toml_package_version(&content),
            Some(expected),
            "{rel_path} version mismatch"
        );
    }

    for rel_path in [
        "bindings/nodejs/package.json",
        "bindings/nodejs/pkgs/sentencex-darwin-arm64/package.json",
        "bindings/nodejs/pkgs/sentencex-darwin-x64/package.json",
        "bindings/nodejs/pkgs/sentencex-linux-arm64/package.json",
        "bindings/nodejs/pkgs/sentencex-linux-x64/package.json",
        "bindings/nodejs/pkgs/sentencex-win32-x64/package.json",
    ] {
        let content = fs::read_to_string(manifest_dir.join(rel_path)).unwrap();
        let versions = extract_json_versions(&content);
        assert_eq!(
            versions,
            vec![expected],
            "{rel_path} version mismatch: {versions:?}"
        );
    }

    let lock_content =
        fs::read_to_string(manifest_dir.join("bindings/nodejs/package-lock.json")).unwrap();
    let lock_versions = extract_json_versions(&lock_content);
    assert_eq!(
        lock_versions.len(),
        7,
        "unexpected number of version entries in package-lock.json"
    );
    for version in lock_versions {
        assert_eq!(
            version, expected,
            "bindings/nodejs/package-lock.json version mismatch"
        );
    }

    let csproj_content =
        fs::read_to_string(manifest_dir.join("bindings/dotnet/Sentencex/Sentencex.csproj"))
            .unwrap();
    assert_eq!(
        extract_csproj_version(&csproj_content),
        Some(expected),
        "bindings/dotnet/Sentencex/Sentencex.csproj version mismatch"
    );
}
