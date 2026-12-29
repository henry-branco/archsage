//! Python module-path mapping + import resolution.
//!
//! The file→dotted-module-path mapping, the module index over every import root
//! (workspace, nested projects, `src/`, package parents), and the
//! resolver that turns one parsed import record into target file paths. Split
//! out of [`super`] (the structure builder) as a cohesive
//! submodule. It owns the module-path DATA ([`MODULE`] + [`file_to_module_path`],
//! which the index and resolver need) and reads it from the Python leaf config
//! (`super::super::cfg`-style `crate::config::load(include_str!("config.toml"))`)
//! — so it depends only on `crate::config` downward and never back up on `super`
//! (keeping the Python module graph acyclic).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Module-path DATA the file→module mapping keys on, resolved once from
/// `python/config.toml`. The mapping LOGIC stays in Rust; the names it keys on
/// are data. `package_init_file` is the implicit package-init stem
/// (`pkg/__init__.py` → module `pkg`); `dot_exts` are the source extensions with
/// a leading dot (`[".py"]`, derived from `extensions`) that `file_to_module_path`
/// strips. Loaded self-contained (depending only on `crate::config`) rather than
/// via the parent `mod.rs`'s `CONFIG`, keeping the Python module graph acyclic.
/// `source_dirs` / `project_markers` name the directories an import can be rooted
/// at besides the workspace (see [`ModuleIndex`]).
pub(super) struct ModuleLists {
    pub(super) package_init_file: String,
    pub(super) dot_exts: Vec<String>,
    pub(super) source_dirs: Vec<String>,
    pub(super) project_markers: Vec<String>,
    stdlib: HashSet<String>,
}

pub(super) static MODULE: LazyLock<ModuleLists> = LazyLock::new(|| {
    let cfg = crate::config::load(include_str!("config.toml"));
    let extensions = crate::config::string_list(&cfg, "extensions");
    let dot_exts = extensions.iter().map(|e| format!(".{e}")).collect();
    ModuleLists {
        package_init_file: cfg
            .get("package_init_file")
            .and_then(|v| v.as_str())
            .expect("python/config.toml `package_init_file`")
            .to_string(),
        dot_exts,
        source_dirs: crate::config::string_list(&cfg, "source_dirs"),
        project_markers: crate::config::string_list(&cfg, "project_markers"),
        stdlib: crate::config::string_list(&cfg, "stdlib_modules")
            .into_iter()
            .collect(),
    }
});

/// `parser/shops/amazon/pdp.py` → `"parser.shops.amazon.pdp"`
/// `parser/shops/amazon/__init__.py` → `"parser.shops.amazon"`
pub(super) fn file_to_module_path(workspace: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(workspace).ok()?;
    let mut parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();

    let last = parts.last_mut()?;
    if *last == MODULE.package_init_file {
        parts.pop();
    } else {
        let stem = MODULE
            .dot_exts
            .iter()
            .find_map(|e| last.strip_suffix(e.as_str()))?;
        *last = stem.to_string();
    }

    if parts.is_empty() {
        return None;
    }
    Some(parts.join("."))
}

/// One directory absolute imports are resolved from — an entry of what would be
/// `sys.path` at runtime.
struct ImportRoot {
    dir: PathBuf,
    /// Files under this directory see the root directly. For `<project>/src` that
    /// is the whole project, so its sibling `tests/` can import the package.
    scope: PathBuf,
    /// The workspace, a nested project or a source directory, as opposed to a root
    /// inferred from where a package sits.
    declared: bool,
    /// Dotted module path → file, relative to `dir`.
    modules: HashMap<String, PathBuf>,
}

/// Every module of the workspace, indexed once per import root.
///
/// The roots are the workspace itself, each nested project (a directory holding a
/// `project_markers` file), the `source_dirs` of either, and the directory above
/// each top-level regular package. The last kind indexes packages only: the loose
/// modules next to a package are not importable just because the package is. It is
/// not inferred inside a source directory: there the root is already known, and
/// `src/acme/json/` without a `src/acme/__init__.py` is still `acme.json`.
pub(super) struct ModuleIndex {
    /// Deepest directory first, so the root nearest to an importing file wins.
    roots: Vec<ImportRoot>,
    workspace: PathBuf,
    files: HashSet<PathBuf>,
}

impl ModuleIndex {
    /// The shallowest root: the workspace contains every other one.
    fn workspace_root(&self) -> &ImportRoot {
        self.roots.last().expect("the workspace is always a root")
    }

    /// The modules next to `file`, when `file` can be a script: running it puts its own
    /// folder first on the import path.
    ///
    /// Not for a file in a package, where `util/aiohttp.py` does not hide the `aiohttp`
    /// library from its neighbors, nor for one below a source directory, whose folders
    /// are packages even without an `__init__.py`. The file itself never answers.
    fn beside(&self, file: &Path, candidates: &[String]) -> Vec<PathBuf> {
        let Some(dir) = file.parent() else {
            return Vec::new();
        };
        let in_package = dir
            .ancestors()
            .take_while(|d| d.starts_with(&self.workspace))
            .any(is_package);
        let in_source_dir = self
            .roots
            .iter()
            .any(|r| r.dir != r.scope && dir != r.dir && dir.starts_with(&r.dir));
        if in_package || in_source_dir {
            return Vec::new();
        }

        let mut hits: Vec<PathBuf> = Vec::new();
        for candidate in candidates {
            let base: PathBuf = dir.join(candidate.split('.').collect::<PathBuf>());
            let module = MODULE.dot_exts.iter().map(|e| {
                let mut p = base.clone().into_os_string();
                p.push(e);
                PathBuf::from(p)
            });
            let package = std::iter::once(base.join(&MODULE.package_init_file));
            // As in Python, a package wins over a module of the same name.
            if let Some(hit) = package
                .chain(module)
                .find(|p| p != file && self.files.contains(p))
                && !hits.contains(&hit)
            {
                hits.push(hit);
            }
        }
        hits
    }

    /// The modules an import in `file` can name, for the import `candidates`
    /// (dotted paths, most specific first).
    ///
    /// A module next to a script comes first (see [`beside`](Self::beside)), then the
    /// nearest root in scope that knows any candidate. Failing that, a
    /// sibling project may provide the package (a monorepo) — but only when exactly
    /// one does, and never through a loose top-level module, which would let some
    /// `other/yaml.py` capture everybody's `import yaml`.
    ///
    /// A standard library name is only looked up in the declared roots in scope: a
    /// package elsewhere that happens to be called `json` is not what was meant.
    fn find(&self, file: &Path, candidates: &[String]) -> Vec<PathBuf> {
        let (near, far): (Vec<_>, Vec<_>) =
            self.roots.iter().partition(|r| file.starts_with(&r.scope));
        let stdlib = candidates.iter().any(|c| is_stdlib(c));

        if !stdlib {
            let hits = self.beside(file, candidates);
            if !hits.is_empty() {
                return hits;
            }
        }
        if let Some(hits) = near
            .iter()
            .filter(|r| r.declared || !stdlib)
            .map(|r| r.lookup(candidates))
            .find(|h| !h.is_empty())
        {
            return hits;
        }
        if stdlib {
            return Vec::new();
        }

        let mut provided: Vec<Vec<PathBuf>> = far
            .iter()
            .map(|r| r.lookup(candidates))
            .filter(|h| !h.is_empty())
            .filter(|h| h.iter().all(|p| !is_loose_module(p, &far)))
            .collect();
        provided.dedup();
        match provided.as_slice() {
            [only] => only.clone(),
            _ => Vec::new(),
        }
    }
}

impl ImportRoot {
    fn lookup(&self, candidates: &[String]) -> Vec<PathBuf> {
        let mut seen: HashSet<&PathBuf> = HashSet::new();
        candidates
            .iter()
            .filter_map(|c| self.modules.get(c))
            .filter(|p| seen.insert(p))
            .cloned()
            .collect()
    }
}

/// Whether the dotted `module` belongs to the Python standard library.
fn is_stdlib(module: &str) -> bool {
    MODULE
        .stdlib
        .contains(module.split('.').next().unwrap_or(module))
}

/// Whether `path` sits directly in one of `roots` (`<root>/yaml.py`), i.e. belongs
/// to no package.
fn is_loose_module(path: &Path, roots: &[&ImportRoot]) -> bool {
    roots.iter().any(|r| path.parent() == Some(r.dir.as_path()))
}

pub(super) fn build_module_index(workspace: &Path, py_files: &[PathBuf]) -> ModuleIndex {
    // dir → scope. A `BTreeMap` keeps the result independent of walk order.
    let mut full: BTreeMap<PathBuf, PathBuf> = BTreeMap::new();
    let mut add_project = |dir: &Path| {
        full.insert(dir.to_path_buf(), dir.to_path_buf());
        for src in MODULE.source_dirs.iter().map(|s| dir.join(s)) {
            // An `__init__.py` makes `src` itself a package, not a root.
            if src.is_dir() && !is_package(&src) {
                full.insert(src, dir.to_path_buf());
            }
        }
    };
    add_project(workspace);
    let dirs: BTreeSet<&Path> = py_files
        .iter()
        .flat_map(|f| f.ancestors().skip(1))
        .filter(|d| d.starts_with(workspace) && *d != workspace)
        .collect();
    for dir in dirs {
        if MODULE.project_markers.iter().any(|m| dir.join(m).is_file()) {
            add_project(dir);
        }
    }

    let mut roots: BTreeMap<PathBuf, ImportRoot> = full
        .into_iter()
        .map(|(dir, scope)| {
            let modules = py_files
                .iter()
                .filter_map(|p| file_to_module_path(&dir, p).map(|m| (m, p.clone())))
                .collect();
            (
                dir.clone(),
                ImportRoot {
                    dir,
                    scope,
                    declared: true,
                    modules,
                },
            )
        })
        .collect();

    let source_roots: Vec<PathBuf> = roots
        .values()
        .filter(|r| r.dir != r.scope)
        .map(|r| r.dir.clone())
        .collect();
    for file in py_files {
        let Some(dir) = package_root(workspace, file) else {
            continue;
        };
        if source_roots.iter().any(|s| dir != *s && dir.starts_with(s)) {
            continue;
        }
        let Some(module) = file_to_module_path(&dir, file) else {
            continue;
        };
        roots
            .entry(dir.clone())
            .or_insert_with(|| ImportRoot {
                scope: dir.clone(),
                dir,
                declared: false,
                modules: HashMap::new(),
            })
            .modules
            .insert(module, file.clone());
    }

    let mut roots: Vec<ImportRoot> = roots.into_values().collect();
    roots.sort_by_key(|r| std::cmp::Reverse(r.dir.components().count()));
    ModuleIndex {
        roots,
        workspace: workspace.to_path_buf(),
        files: py_files.iter().cloned().collect(),
    }
}

fn is_package(dir: &Path) -> bool {
    dir.join(&MODULE.package_init_file).is_file()
}

/// The directory above the outermost regular package holding `file` (the unbroken
/// `__init__.py` chain), or `None` when `file` is in no package or the chain
/// reaches the workspace itself.
fn package_root(workspace: &Path, file: &Path) -> Option<PathBuf> {
    let mut dir = file.parent()?;
    if !is_package(dir) {
        return None;
    }
    while is_package(dir) {
        if dir == workspace {
            return None;
        }
        dir = dir.parent()?;
    }
    Some(dir.to_path_buf())
}

// ---------------------------------------------------------------------------
// Import resolution
// ---------------------------------------------------------------------------

/// Resolve one import record of `file` to a set of target file paths in this
/// project.
///
/// A relative import is anchored at the file's own package, so it is resolved by
/// location (`current_mod`, workspace-relative); an absolute one goes through the
/// import roots.
pub(super) fn resolve_import(
    base: &str,
    names: &[String],
    file: &Path,
    current_mod: &str,
    index: &ModuleIndex,
) -> Vec<PathBuf> {
    let is_init = file
        .file_name()
        .is_some_and(|n| n.to_string_lossy() == MODULE.package_init_file);
    let abs_base = absolute_base(base, current_mod, is_init);

    let mut candidates: Vec<String> = names
        .iter()
        .map(|name| {
            if abs_base.is_empty() {
                name.clone()
            } else {
                format!("{abs_base}.{name}")
            }
        })
        .collect();
    // The base itself: a plain `import X.Y.Z`, or `from X import symbol`.
    if !abs_base.is_empty() {
        candidates.push(abs_base);
    }

    if base.starts_with('.') {
        index.workspace_root().lookup(&candidates)
    } else {
        index.find(file, &candidates)
    }
}

/// Turn a possibly-relative base like `"."`, `".utils"`, `"..shops"` into
/// an absolute dotted module path using `current_mod` as the anchor.
///
/// One dot means the current package. For a plain module that is its parent; an
/// `__init__.py` (`is_init`) already maps to the package itself.
pub(super) fn absolute_base(base: &str, current_mod: &str, is_init: bool) -> String {
    if !base.starts_with('.') {
        return base.to_string();
    }

    let dots = base.chars().take_while(|&c| c == '.').count();
    let suffix = base[dots..].to_string(); // part after dots (may be empty)

    let parts: Vec<&str> = current_mod.split('.').collect();
    let keep = parts.len().saturating_sub(dots - usize::from(is_init));
    let pkg = parts[..keep].join(".");

    if suffix.is_empty() {
        pkg
    } else if pkg.is_empty() {
        suffix
    } else {
        format!("{pkg}.{suffix}")
    }
}
