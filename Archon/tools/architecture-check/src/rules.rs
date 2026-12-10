//! The rules, encoded once. Changing one is a design question for the user.

/// Each crate with the `archon-*` crates it may depend on, both without the
/// `archon-` prefix. This is the table in `docs/architecture.md`.
pub(crate) const ALLOWED_EDGES: &[(&str, &[&str])] = &[
    ("storage", &[]),
    ("runtime", &["storage"]),
    ("ipc", &[]),
    ("model-access", &["storage", "runtime"]),
    ("collect", &["storage", "runtime"]),
    ("link", &["storage", "runtime", "model-access", "collect"]),
    (
        "analyze",
        &["storage", "runtime", "model-access", "collect", "link"],
    ),
    (
        "approve",
        &["storage", "runtime", "model-access", "collect", "analyze"],
    ),
    (
        "exposure",
        &[
            "storage",
            "runtime",
            "model-access",
            "collect",
            "analyze",
            "approve",
        ],
    ),
    (
        "measurement",
        &[
            "storage",
            "runtime",
            "model-access",
            "collect",
            "link",
            "analyze",
            "approve",
        ],
    ),
    (
        "service",
        &[
            "storage",
            "runtime",
            "ipc",
            "model-access",
            "collect",
            "link",
            "analyze",
            "approve",
            "exposure",
            "measurement",
        ],
    ),
    ("cli", &["storage", "runtime", "ipc", "model-access"]),
    ("hook", &["ipc", "collect"]),
    ("mcp", &["storage", "runtime", "model-access", "exposure"]),
    (
        "desktop",
        &[
            "storage",
            "ipc",
            "collect",
            "link",
            "analyze",
            "approve",
            "measurement",
        ],
    ),
];

/// Storage engine libraries, which only `archon-storage` may declare (STO-9).
pub(crate) const ENGINE_CRATES: &[&str] = &[
    "rusqlite",
    "libsqlite3-sys",
    "lancedb",
    "lance",
    "lance-graph",
];

/// Crates that open network connections or start processes, which only
/// `archon-model-access` may declare (MDA-1). Add a crate here when the
/// workspace adopts one. Local IPC crates do not belong here.
pub(crate) const NETWORK_AND_PROCESS_CRATES: &[&str] = &[
    "reqwest",
    "hyper",
    "hyper-util",
    "ureq",
    "curl",
    "isahc",
    "h2",
    "quinn",
    "tonic",
    "tungstenite",
    "tokio-tungstenite",
    "async-process",
    "command-group",
    "duct",
    "process-wrap",
    "subprocess",
];
