//! Tests for `python/structure.rs` (wired via `#[path]` from that source).

use super::*;

#[test]
fn py_is_test_path_matches_conventions() {
    for p in [
        "tests/test_x.py",
        "pkg/tests/helper.py",
        "test/helper.py",
        "conftest.py",
        "pkg/conftest.py",
        "test_module.py",
        "pkg/test_module.py",
        "module_test.py",
    ] {
        assert!(py_is_test_path(p), "should be a test: {p}");
    }
    for p in [
        "pkg/module.py",
        "pkg/contest.py",    // not a `tests` dir component
        "pkg/test_data.txt", // `test_` but not `.py`
        "latest.py",
    ] {
        assert!(!py_is_test_path(p), "should not be a test: {p}");
    }
}

#[test]
fn test_convention_lists_load_from_config() {
    // The moved DATA lists resolve from `python/config.toml` verbatim.
    assert_eq!(KINDS.test_dirs, ["tests", "test"]);
    assert_eq!(KINDS.test_files, ["conftest.py"]);
    assert_eq!(KINDS.test_prefixes, ["test_"]);
    assert_eq!(KINDS.test_suffixes, ["_test.py"]);
}

#[test]
fn import_edge_kinds_resolve_against_published_vocab() {
    // The tagged kind is validated against the merged `[edge_kinds]` (inherited
    // `uses` from defaults.toml) — never a bare literal.
    assert_eq!(import_edge_kind(false), "uses");
}

#[test]
fn py_visibility_str_classifies_by_underscore_convention() {
    // The naming-convention LOGIC is a Python syntax rule; the output strings are
    // config DATA (`[visibility]`). Cover all three branches.
    assert_eq!(py_visibility_str("mod"), "public");
    assert_eq!(py_visibility_str("_mod"), "restricted");
    assert_eq!(py_visibility_str("__mod"), "private");
    // A trailing dunder (`__init__`) is NOT name-mangled → restricted, not private.
    assert_eq!(py_visibility_str("__init__"), "restricted");
}

#[test]
fn analyze_resolves_aliased_from_import_and_skips_root_init() {
    use crate::test_support::write_file;
    let tmp = tempfile::TempDir::new().unwrap();
    let root = tmp.path();
    // A root-level `__init__.py` maps to no module path → skipped by `analyze`.
    write_file(root, "__init__.py", "");
    write_file(root, "pkg/__init__.py", "");
    write_file(root, "pkg/b.py", "x = 1\n");
    // `b as c` is an `aliased_import`; resolution keys on its `name` field (`b`).
    write_file(root, "pkg/a.py", "from pkg import b as c\nprint(c)\n");

    let g = analyze(root, false, &crate::test_support::IGNORE_ALL).unwrap();
    let a = root.join("pkg/a.py").to_string_lossy().into_owned();
    let b = root.join("pkg/b.py").to_string_lossy().into_owned();
    assert!(
        g.edges
            .iter()
            .any(|e| e.source == a && e.target == b && e.kind == "uses"),
        "aliased `from pkg import b as c` resolves to pkg/b.py: {:?}",
        g.edges
    );
}

#[test]
fn file_to_module_path_maps_and_rejects() {
    let ws = std::path::Path::new("/proj");
    // `pkg/__init__.py` → the package; `pkg/mod.py` → the dotted module.
    assert_eq!(
        file_to_module_path(ws, std::path::Path::new("/proj/pkg/mod.py")).as_deref(),
        Some("pkg.mod")
    );
    assert_eq!(
        file_to_module_path(ws, std::path::Path::new("/proj/pkg/__init__.py")).as_deref(),
        Some("pkg")
    );
    // A root-level `__init__.py` collapses to an empty path → None.
    assert_eq!(
        file_to_module_path(ws, std::path::Path::new("/proj/__init__.py")),
        None
    );
    // A non-`.py` file is not a module → None.
    assert_eq!(
        file_to_module_path(ws, std::path::Path::new("/proj/pkg/data.txt")),
        None
    );
}

#[test]
fn absolute_base_resolves_relative_imports() {
    // A non-relative base passes through unchanged.
    assert_eq!(absolute_base("pkg.mod", "a.b", false), "pkg.mod");
    // `.utils` → a sibling under the current package.
    assert_eq!(absolute_base(".utils", "pkg.mod", false), "pkg.utils");
    // Bare `.` (no suffix) → the current package itself (suffix-empty branch).
    assert_eq!(absolute_base(".", "pkg.mod", false), "pkg");
    // `..x` walks above the single-segment root → pkg empty, the suffix wins.
    assert_eq!(absolute_base("..x", "a", false), "x");
    // `pkg/sub/__init__.py` IS `pkg.sub`: one dot stays there, two go to `pkg`.
    assert_eq!(absolute_base(".z", "pkg.sub", true), "pkg.sub.z");
    assert_eq!(absolute_base(".", "pkg.sub", true), "pkg.sub");
    assert_eq!(absolute_base("..z", "pkg.sub", true), "pkg.z");
}

/// Analyze `files` (path, content) in a temp workspace → sorted
/// `"source -> target"` edges, workspace-relative.
fn edges_of(files: &[(&str, &str)]) -> Vec<String> {
    let tmp = tempfile::TempDir::new().unwrap();
    let root = tmp.path();
    for (path, content) in files {
        crate::test_support::write_file(root, path, content);
    }
    let g = analyze(root, false, &crate::test_support::IGNORE_ALL).unwrap();
    let rel = |id: &str| {
        Path::new(id)
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| id.to_string())
    };
    let mut out: Vec<String> = g
        .edges
        .iter()
        .map(|e| format!("{} -> {}", rel(&e.source), rel(&e.target)))
        .collect();
    out.sort();
    out
}

#[test]
fn relative_imports_in_package_init_resolve() {
    assert_eq!(
        edges_of(&[
            (
                "shop/__init__.py",
                "from .app import A\nfrom . import util\n"
            ),
            ("shop/app.py", "A = 1\n"),
            ("shop/util.py", ""),
            (
                "shop/sub/__init__.py",
                "from ..app import A\nfrom .z import Z\n"
            ),
            ("shop/sub/z.py", "Z = 1\n"),
        ]),
        [
            "shop/__init__.py -> shop/app.py",
            "shop/__init__.py -> shop/util.py",
            "shop/sub/__init__.py -> shop/app.py",
            "shop/sub/__init__.py -> shop/sub/z.py",
        ]
    );
}

#[test]
fn src_layout_absolute_imports_resolve() {
    // A real cycle between `a` and `b`, plus a test importing the package from
    // outside `src/`. `b` lazily imports inside a function.
    assert_eq!(
        edges_of(&[
            ("pyproject.toml", ""),
            ("src/shop/__init__.py", ""),
            ("src/shop/a.py", "from shop.b import B\nimport json\n"),
            ("src/shop/b.py", "def f():\n    from shop.a import A\n"),
            ("tests/test_a.py", "from shop.a import A\n"),
        ]),
        [
            "src/shop/a.py -> ext:json",
            "src/shop/a.py -> src/shop/b.py",
            "src/shop/b.py -> src/shop/a.py",
            "tests/test_a.py -> src/shop/a.py",
        ]
    );
}

#[test]
fn src_with_init_is_a_package_not_a_root() {
    assert_eq!(
        edges_of(&[
            ("src/__init__.py", ""),
            ("src/a.py", "from src.b import B\nimport json\n"),
            ("src/b.py", ""),
            ("src/json.py", ""),
        ]),
        ["src/a.py -> ext:json", "src/a.py -> src/b.py"]
    );
}

#[test]
fn monorepo_imports_resolve_within_and_across_projects() {
    assert_eq!(
        edges_of(&[
            ("services/api/pyproject.toml", ""),
            ("services/api/api/__init__.py", ""),
            ("services/api/api/h.py", ""),
            (
                "services/api/api/x.py",
                "from core.k import K\nfrom api.h import H\n"
            ),
            ("services/core/pyproject.toml", ""),
            ("services/core/src/core/__init__.py", ""),
            ("services/core/src/core/k.py", ""),
        ]),
        [
            "services/api/api/x.py -> services/api/api/h.py",
            "services/api/api/x.py -> services/core/src/core/k.py",
        ]
    );
}

#[test]
fn same_named_packages_resolve_to_the_nearest_project() {
    // `one` and `two` both ship `app`: each sees its own. `three` has none, and
    // guessing between the two would invent coupling → external.
    assert_eq!(
        edges_of(&[
            ("one/setup.py", ""),
            ("one/app/__init__.py", ""),
            ("one/app/m.py", ""),
            ("one/app/x.py", "from app.m import M\n"),
            ("two/setup.py", ""),
            ("two/app/__init__.py", ""),
            ("two/app/m.py", ""),
            ("two/app/x.py", "from app.m import M\n"),
            ("three/setup.py", ""),
            ("three/x.py", "from app.m import M\n"),
        ]),
        [
            "one/app/x.py -> one/app/m.py",
            "three/x.py -> ext:app",
            "two/app/x.py -> two/app/m.py",
        ]
    );
}

#[test]
fn loose_module_elsewhere_does_not_capture_a_third_party_import() {
    assert_eq!(
        edges_of(&[
            ("one/setup.py", ""),
            ("one/yaml.py", ""),
            ("two/setup.py", ""),
            ("two/x.py", "import yaml\n"),
            // A package's parent directory is a root for the package only.
            ("lib/pkg/__init__.py", ""),
            ("lib/pkg/m.py", "import yaml\nfrom pkg.n import N\n"),
            ("lib/pkg/n.py", ""),
            ("lib/yaml.py", ""),
        ]),
        [
            "lib/pkg/m.py -> ext:yaml",
            "lib/pkg/m.py -> lib/pkg/n.py",
            "two/x.py -> ext:yaml",
        ]
    );
}

#[test]
fn stdlib_import_is_not_captured_by_a_nested_package() {
    // `src/acme` is a namespace package (no `__init__.py`), so `json` is `acme.json`.
    assert_eq!(
        edges_of(&[
            ("pyproject.toml", ""),
            (
                "src/acme/a.py",
                "import json\nimport yaml\nfrom acme.json import x\n"
            ),
            ("src/acme/json/__init__.py", ""),
            ("src/acme/yaml/__init__.py", ""),
        ]),
        [
            "src/acme/a.py -> ext:json",
            "src/acme/a.py -> ext:yaml",
            "src/acme/a.py -> src/acme/json/__init__.py",
        ]
    );
    // The same without a source directory.
    assert_eq!(
        edges_of(&[
            ("acme/a.py", "from json import loads\n"),
            ("acme/json/__init__.py", ""),
        ]),
        ["acme/a.py -> ext:json"]
    );
}

#[test]
fn stdlib_import_is_not_captured_by_another_project() {
    // ruff keeps a copy of `tomllib` in the resources of an unrelated crate.
    assert_eq!(
        edges_of(&[
            ("tools/generate.py", "import tomllib\nimport vendored\n"),
            ("bench/resources/tomllib/__init__.py", ""),
            ("bench/resources/vendored/__init__.py", ""),
        ]),
        [
            "tools/generate.py -> bench/resources/vendored/__init__.py",
            "tools/generate.py -> ext:tomllib",
        ]
    );
}

#[test]
fn project_module_named_like_the_stdlib_wins_at_its_own_root() {
    // Run from the project directory, `types.py` shadows the standard library.
    assert_eq!(
        edges_of(&[("a.py", "import types\n"), ("types.py", "")]),
        ["a.py -> types.py"]
    );
}

/// Like [`edges_of`], keeping only the type-only edges.
fn type_only_edges_of(files: &[(&str, &str)]) -> Vec<String> {
    let tmp = tempfile::TempDir::new().unwrap();
    for (path, content) in files {
        crate::test_support::write_file(tmp.path(), path, content);
    }
    let name = |id: &str| id.rsplit(['/', '\\']).next().unwrap_or(id).to_string();
    let g = analyze(tmp.path(), false, &crate::test_support::IGNORE_ALL).unwrap();
    let mut out: Vec<String> = g
        .edges
        .iter()
        .filter(|e| e.kind == import_edge_kind(true))
        .map(|e| format!("{} -> {}", name(&e.source), name(&e.target)))
        .collect();
    out.sort();
    out
}

#[test]
fn a_script_sees_the_modules_next_to_it() {
    assert_eq!(
        edges_of(&[
            ("pyproject.toml", ""),
            ("helper.py", ""),
            ("scripts/run.py", "import helper\nfrom tools.db import q\n"),
            ("scripts/helper.py", ""),
            ("scripts/tools/db.py", ""),
        ]),
        [
            "scripts/run.py -> scripts/helper.py",
            "scripts/run.py -> scripts/tools/db.py",
        ]
    );
}

#[test]
fn a_neighbor_does_not_hide_a_library() {
    // In a package, below a source directory, the file itself, the standard library.
    assert_eq!(
        edges_of(&[
            ("pyproject.toml", ""),
            ("app/__init__.py", ""),
            ("app/util/aiohttp.py", ""),
            ("app/util/net.py", "import aiohttp\n"),
            ("src/acme/redis.py", ""),
            ("src/acme/cache.py", "import redis\n"),
            ("scripts/yaml.py", "import yaml\n"),
            ("scripts/json.py", ""),
            ("scripts/run.py", "import json\n"),
        ]),
        [
            "app/util/net.py -> ext:aiohttp",
            "scripts/run.py -> ext:json",
            "scripts/yaml.py -> ext:yaml",
            "src/acme/cache.py -> ext:redis",
        ]
    );
}

#[test]
fn type_checking_imports_are_type_only() {
    assert_eq!(
        type_only_edges_of(&[
            (
                "a.py",
                "import typing as t\n\
                 if TYPE_CHECKING:\n    import b\n    if X:\n        import c\n\
                 else:\n    import d\n\
                 if t.TYPE_CHECKING:\n    import e\n\
                 if not TYPE_CHECKING:\n    import f\nelse:\n    import g\n\
                 if TYPE_CHECKING or X:\n    import h\n",
            ),
            ("b.py", ""),
            ("c.py", ""),
            ("d.py", ""),
            ("e.py", ""),
            ("f.py", ""),
            ("g.py", ""),
            ("h.py", ""),
        ]),
        [
            "a.py -> b.py",
            "a.py -> c.py",
            "a.py -> e.py",
            "a.py -> g.py"
        ]
    );
}

#[test]
fn a_runtime_import_outweighs_a_type_only_one() {
    let files = [
        ("a.py", "if TYPE_CHECKING:\n    import b\nimport b\n"),
        ("b.py", ""),
    ];
    assert!(type_only_edges_of(&files).is_empty());
    assert_eq!(edges_of(&files), ["a.py -> b.py"]);
}
