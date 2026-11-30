//! Component kinds and their 24 px stroke glyphs (1.8 px stroke, round caps), the same
//! family as the ENLU `Icon` component.

/// A component kind the editor offers.
pub struct Kind {
    pub id: &'static str,
    pub name: &'static str,
    pub family: Family,
    pub hint: &'static str,
}

/// Broad role of a kind, for styles that colour by role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// People, apps and devices at the edge of the system.
    Edge,
    /// Code that runs: services, functions, workers, gateways.
    Compute,
    /// Where state lives.
    Data,
    /// Queues, streams and buses.
    Messaging,
    /// Systems someone else runs.
    External,
    /// Models and inference.
    Ai,
    Note,
}

pub const KINDS: &[Kind] = &[
    Kind { id: "person", name: "Person", family: Family::Edge, hint: "A user, customer or operator" },
    Kind { id: "client", name: "Client app", family: Family::Edge, hint: "Web, mobile or desktop front end" },
    Kind { id: "device", name: "Device", family: Family::Edge, hint: "Hardware, sensor or IoT device" },
    Kind { id: "gateway", name: "Gateway", family: Family::Compute, hint: "API gateway, load balancer or proxy" },
    Kind { id: "service", name: "Service", family: Family::Compute, hint: "A deployable backend service" },
    Kind { id: "function", name: "Function", family: Family::Compute, hint: "Serverless or edge function" },
    Kind { id: "worker", name: "Worker", family: Family::Compute, hint: "Background job, cron or consumer" },
    Kind { id: "database", name: "Database", family: Family::Data, hint: "SQL or NoSQL store" },
    Kind { id: "cache", name: "Cache", family: Family::Data, hint: "In-memory cache such as Redis" },
    Kind { id: "storage", name: "Storage", family: Family::Data, hint: "Object, blob or file storage" },
    Kind { id: "queue", name: "Queue", family: Family::Messaging, hint: "Queue, stream or event bus" },
    Kind { id: "model", name: "AI model", family: Family::Ai, hint: "Model, inference endpoint or vector index" },
    Kind { id: "external", name: "External", family: Family::External, hint: "Third-party API or partner system" },
    Kind { id: "note", name: "Note", family: Family::Note, hint: "A sticky note on the diagram" },
];

/// The kind with this id, falling back to `service`.
pub fn kind(id: &str) -> &'static Kind {
    KINDS.iter().find(|k| k.id == id).unwrap_or(&KINDS[4])
}

pub fn is_kind(id: &str) -> bool {
    KINDS.iter().any(|k| k.id == id)
}

/// Path data of the glyph for `kind`, on a 24 px grid.
pub fn path(kind: &str) -> &'static str {
    match kind {
        "person" => "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4.5 21a7.5 7.5 0 0 1 15 0",
        "client" => "M3 5h18v14H3zM3 9h18M6.5 7h.01M9.5 7h.01",
        "device" => "M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4",
        "gateway" => "M12 3l8 3.5v5.5c0 4.8-3.4 8-8 9-4.6-1-8-4.2-8-9V6.5zM8.5 12h7M13 9.5l2.5 2.5-2.5 2.5",
        "function" => "M7 4h3l7 16M11.8 10.5 7 20",
        "worker" => "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1",
        "database" => "M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3",
        "cache" => "M13 2 4.5 13.5h6.5L10 22l8.5-11.5H12z",
        "storage" => "M3 6.5A1.5 1.5 0 0 1 4.5 5H9l2 2h8.5A1.5 1.5 0 0 1 21 8.5v9a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 17.5z",
        "queue" => "M3 6h13l5 6-5 6H3zM8 6v12M12.5 6v12",
        "model" => "M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8zM18.5 15.5l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8z",
        "external" => "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c2.4 2.5 3.6 5.5 3.6 9s-1.2 6.5-3.6 9c-2.4-2.5-3.6-5.5-3.6-9S9.6 5.5 12 3z",
        "note" => "M5 3h10l4 4v14H5zM15 3v4h4M8.5 12h7M8.5 16h4.5",
        // service, and anything unknown
        _ => "M12 3l8 4.5v9L12 21l-8-4.5v-9zM12 12l8-4.5M12 12v9M12 12 4 7.5",
    }
}
