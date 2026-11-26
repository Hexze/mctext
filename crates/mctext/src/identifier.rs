pub(crate) const DEFAULT_NAMESPACE: &str = "minecraft";

/// A resource location with its namespace spelled out: `block/stone` becomes
/// `minecraft:block/stone`.
pub(crate) fn qualify(id: &str) -> String {
    match id.split_once(':') {
        Some(_) => id.to_string(),
        None => format!("{DEFAULT_NAMESPACE}:{id}"),
    }
}

/// The namespace and path of a resource location.
#[cfg(feature = "font")]
pub(crate) fn split(id: &str) -> (&str, &str) {
    id.split_once(':').unwrap_or((DEFAULT_NAMESPACE, id))
}
