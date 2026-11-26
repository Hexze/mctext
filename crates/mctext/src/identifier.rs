pub(crate) const DEFAULT_NAMESPACE: &str = "minecraft";

pub(crate) fn qualify(id: &str) -> String {
    match id.split_once(':') {
        Some(_) => id.to_string(),
        None => format!("{DEFAULT_NAMESPACE}:{id}"),
    }
}

#[cfg(feature = "font")]
pub(crate) fn split(id: &str) -> (&str, &str) {
    id.split_once(':').unwrap_or((DEFAULT_NAMESPACE, id))
}
