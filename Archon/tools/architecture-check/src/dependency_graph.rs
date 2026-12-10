use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

/// The dependencies each workspace member declares, by package name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct DependencyGraph {
    members: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    /// The package's own name, even when the manifest renames it.
    name: String,
}

impl DependencyGraph {
    /// Builds a graph from `(member, dependencies)` pairs.
    pub(crate) fn new(members: &[(&str, &[&str])]) -> Self {
        let members = members
            .iter()
            .map(|(member, dependencies)| {
                let dependencies = dependencies.iter().map(|name| (*name).to_owned()).collect();
                ((*member).to_owned(), dependencies)
            })
            .collect();
        Self { members }
    }

    /// Reads the graph of the workspace that holds `manifest`.
    ///
    /// Panics when `cargo metadata` fails or its output cannot be read, since
    /// the check cannot pass without it.
    pub(crate) fn from_workspace(manifest: &Path) -> Self {
        let output = Command::new(env!("CARGO"))
            .args(["metadata", "--format-version", "1", "--no-deps"])
            .arg("--manifest-path")
            .arg(manifest)
            .output()
            .expect("cargo metadata starts");
        assert!(
            output.status.success(),
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        // With `--no-deps`, the packages are exactly the workspace members.
        let metadata: Metadata =
            serde_json::from_slice(&output.stdout).expect("cargo metadata prints its format");
        let members = metadata
            .packages
            .into_iter()
            .map(|package| {
                let dependencies = package.dependencies.into_iter().map(|d| d.name).collect();
                (package.name, dependencies)
            })
            .collect();
        Self { members }
    }

    /// The members with their declared dependencies, in name order.
    pub(crate) fn members(&self) -> impl Iterator<Item = (&str, &BTreeSet<String>)> {
        self.members
            .iter()
            .map(|(name, dependencies)| (name.as_str(), dependencies))
    }

    /// A shortest chain of dependencies from `from` to `to`, with both ends,
    /// or `None` when `to` cannot be reached.
    pub(crate) fn path(&self, from: &str, to: &str) -> Option<Vec<String>> {
        let mut paths = vec![vec![from.to_owned()]];
        let mut seen = BTreeSet::from([from.to_owned()]);
        let mut next = 0;
        while let Some(path) = paths.get(next).cloned() {
            next += 1;
            let dependencies = path.last().and_then(|last| self.members.get(last));
            for dependency in dependencies.into_iter().flatten() {
                if !seen.insert(dependency.clone()) {
                    continue;
                }
                let mut longer = path.clone();
                longer.push(dependency.clone());
                if dependency == to {
                    return Some(longer);
                }
                paths.push(longer);
            }
        }
        None
    }
}
