use crate::dependency_graph::DependencyGraph;
use crate::rules::{ALLOWED_EDGES, ENGINE_CRATES, NETWORK_AND_PROCESS_CRATES};
use crate::violation::Violation;

const PREFIX: &str = "archon-";
const STORAGE: &str = "archon-storage";
const MODEL_ACCESS: &str = "archon-model-access";
const COLLECT: &str = "archon-collect";

/// Every rule `graph` breaks, in a stable order. Empty when it keeps them all.
pub(crate) fn check(graph: &DependencyGraph) -> Vec<Violation> {
    let mut violations = Vec::new();
    for (member, dependencies) in graph.members() {
        for dependency in dependencies {
            let name = dependency.as_str();
            if name.starts_with(PREFIX) && !is_marked(member, name) {
                violations.push(Violation::UnmarkedEdge {
                    from: member.to_owned(),
                    to: dependency.clone(),
                });
            }
            if member != STORAGE && ENGINE_CRATES.contains(&name) {
                violations.push(Violation::EngineOutsideStorage {
                    member: member.to_owned(),
                    dependency: dependency.clone(),
                });
            }
            if member != MODEL_ACCESS && NETWORK_AND_PROCESS_CRATES.contains(&name) {
                violations.push(Violation::NetworkOutsideModelAccess {
                    member: member.to_owned(),
                    dependency: dependency.clone(),
                });
            }
        }
    }
    if let Some(path) = graph.path(COLLECT, MODEL_ACCESS) {
        violations.push(Violation::CollectReachesModelAccess { path });
    }
    violations
}

fn is_marked(from: &str, to: &str) -> bool {
    let (Some(from), Some(to)) = (from.strip_prefix(PREFIX), to.strip_prefix(PREFIX)) else {
        return false;
    };
    ALLOWED_EDGES
        .iter()
        .any(|(row, allowed)| *row == from && allowed.contains(&to))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use super::*;

    fn crate_names() -> impl Iterator<Item = String> {
        ALLOWED_EDGES
            .iter()
            .map(|(row, _)| format!("{PREFIX}{row}"))
    }

    /// The table in `docs/architecture.md`, as each row's marked columns.
    fn documented_table() -> Vec<(String, BTreeSet<String>)> {
        let document = include_str!("../../../docs/architecture.md");
        let mut rows = document
            .lines()
            .skip_while(|line| !line.starts_with("| Crate | storage |"));
        let cells = |line: &str| -> Vec<String> {
            line.trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().trim_matches('`').to_owned())
                .collect()
        };
        let columns = cells(rows.next().expect("the table has a header"));
        rows.skip(1)
            .take_while(|line| line.starts_with('|'))
            .map(|line| {
                let row = cells(line);
                let marked = columns
                    .iter()
                    .zip(&row)
                    .filter(|(_, mark)| *mark == "✓")
                    .map(|(column, _)| column.clone())
                    .collect();
                (row[0].clone(), marked)
            })
            .collect()
    }

    #[test]
    fn the_workspace_keeps_every_rule() {
        // Given
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
        let graph = DependencyGraph::from_workspace(&manifest);
        let members: BTreeSet<&str> = graph.members().map(|(name, _)| name).collect();
        assert!(
            crate_names().all(|name| members.contains(name.as_str())),
            "a row of the table names no workspace member"
        );

        assert!(
            graph.path("archon-service", STORAGE).is_some(),
            "the graph holds no dependencies"
        );

        // When
        let violations = check(&graph);

        // Then
        let report: Vec<String> = violations.iter().map(ToString::to_string).collect();
        assert!(report.is_empty(), "{}", report.join("\n"));
    }

    #[test]
    fn the_encoded_table_matches_the_documented_one() {
        // Given
        let encoded_rows = ALLOWED_EDGES.iter();

        // When
        let documented = documented_table();

        // Then
        let encoded: Vec<(String, BTreeSet<String>)> = encoded_rows
            .map(|(row, allowed)| {
                let allowed = allowed.iter().map(|name| (*name).to_owned()).collect();
                (format!("{PREFIX}{row}"), allowed)
            })
            .collect();
        assert_eq!(documented, encoded);
    }

    #[test]
    fn every_unmarked_edge_is_reported() {
        let documented = documented_table();
        for from in crate_names() {
            for to in crate_names().filter(|to| *to != from) {
                // Given
                let graph = DependencyGraph::new(&[(&from, &[&to])]);

                // When
                let violations = check(&graph);

                // Then
                let unmarked = Violation::UnmarkedEdge {
                    from: from.clone(),
                    to: to.clone(),
                };
                let column = &to[PREFIX.len()..];
                let marked = documented
                    .iter()
                    .any(|(row, columns)| *row == from && columns.contains(column));
                assert_eq!(violations.contains(&unmarked), !marked, "{from} -> {to}");
            }
        }
    }

    #[test]
    fn an_archon_edge_of_or_to_a_crate_without_a_row_is_reported() {
        for (from, to) in [
            ("architecture-check", "archon-storage"),
            ("archon-new", "archon-storage"),
            ("archon-service", "archon-new"),
        ] {
            // Given
            let graph = DependencyGraph::new(&[(from, &[to])]);

            // When
            let violations = check(&graph);

            // Then
            let expected = Violation::UnmarkedEdge {
                from: from.to_owned(),
                to: to.to_owned(),
            };
            assert_eq!(violations, [expected]);
        }
    }

    #[test]
    fn sto_9_an_engine_outside_storage_is_reported() {
        let members: Vec<String> = crate_names()
            .filter(|name| name != STORAGE)
            .chain(["architecture-check".to_owned()])
            .collect();
        for member in &members {
            for &engine in ENGINE_CRATES {
                // Given
                let graph = DependencyGraph::new(&[(member, &[engine])]);

                // When
                let violations = check(&graph);

                // Then
                let expected = Violation::EngineOutsideStorage {
                    member: member.clone(),
                    dependency: engine.to_owned(),
                };
                assert_eq!(violations, [expected]);
            }
        }
    }

    #[test]
    fn mda_1_a_network_or_process_crate_outside_model_access_is_reported() {
        let members: Vec<String> = crate_names()
            .filter(|name| name != MODEL_ACCESS)
            .chain(["architecture-check".to_owned()])
            .collect();
        for member in &members {
            for &dependency in NETWORK_AND_PROCESS_CRATES {
                // Given
                let graph = DependencyGraph::new(&[(member, &[dependency])]);

                // When
                let violations = check(&graph);

                // Then
                let expected = Violation::NetworkOutsideModelAccess {
                    member: member.clone(),
                    dependency: dependency.to_owned(),
                };
                assert_eq!(violations, [expected]);
            }
        }
    }

    #[test]
    fn col_6_collect_reaching_model_access_is_reported() {
        type Members<'a> = &'a [(&'a str, &'a [&'a str])];
        let cases: &[(Members<'_>, &[&str])] = &[
            (&[(COLLECT, &[MODEL_ACCESS])], &[COLLECT, MODEL_ACCESS]),
            (
                &[
                    (COLLECT, &["archon-runtime"]),
                    ("archon-runtime", &["archon-storage"]),
                    ("archon-storage", &[MODEL_ACCESS]),
                ],
                &[COLLECT, "archon-runtime", "archon-storage", MODEL_ACCESS],
            ),
        ];
        for (members, path) in cases {
            // Given
            let graph = DependencyGraph::new(members);

            // When
            let violations = check(&graph);

            // Then
            let expected = Violation::CollectReachesModelAccess {
                path: path.iter().map(|name| (*name).to_owned()).collect(),
            };
            assert!(violations.contains(&expected), "{violations:?}");
        }
    }

    #[test]
    fn a_graph_that_keeps_every_rule_reports_nothing() {
        // Given: every marked edge, each engine in storage, and each network
        // crate in model access.
        let rows: Vec<(String, Vec<String>)> = ALLOWED_EDGES
            .iter()
            .map(|(row, allowed)| {
                let member = format!("{PREFIX}{row}");
                let mut dependencies: Vec<String> = allowed
                    .iter()
                    .map(|name| format!("{PREFIX}{name}"))
                    .collect();
                dependencies.push("serde".to_owned());
                let own = match member.as_str() {
                    STORAGE => ENGINE_CRATES,
                    MODEL_ACCESS => NETWORK_AND_PROCESS_CRATES,
                    _ => &[],
                };
                dependencies.extend(own.iter().map(|name| (*name).to_owned()));
                (member, dependencies)
            })
            .collect();
        let borrowed: Vec<(&str, Vec<&str>)> = rows
            .iter()
            .map(|(member, dependencies)| {
                let dependencies = dependencies.iter().map(String::as_str).collect();
                (member.as_str(), dependencies)
            })
            .collect();
        let members: Vec<(&str, &[&str])> = borrowed
            .iter()
            .map(|(member, dependencies)| (*member, dependencies.as_slice()))
            .collect();
        let graph = DependencyGraph::new(&members);

        // When
        let violations = check(&graph);

        // Then
        assert_eq!(violations, []);
    }
}
