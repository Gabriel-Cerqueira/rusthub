//! Inferência de tags automáticas para serviços e runtimes de desenvolvimento.

/// Infere uma tag amigável com base na porta e no nome opcional do processo.
pub fn infer_dev_tag(port: u16, process_name: Option<&str>) -> Option<&'static str> {
    let name_lower = process_name.map(|n| n.to_lowercase()).unwrap_or_default();

    if name_lower.contains("node") || name_lower.contains("bun") || name_lower.contains("deno") {
        return Some("Node/JS");
    }
    if name_lower.contains("cargo") || name_lower.contains("rust") {
        return Some("Rust/Dev");
    }
    if name_lower.contains("python")
        || name_lower.contains("uvicorn")
        || name_lower.contains("gunicorn")
    {
        return Some("Python/API");
    }
    if name_lower.contains("postgres") {
        return Some("PostgreSQL");
    }
    if name_lower.contains("mysqld") || name_lower.contains("mariadb") {
        return Some("MySQL");
    }
    if name_lower.contains("redis") {
        return Some("Redis");
    }
    if name_lower.contains("docker") || name_lower.contains("com.docker") {
        return Some("Docker");
    }
    if name_lower.contains("java") || name_lower.contains("spring") {
        return Some("Java/JVM");
    }
    if name_lower.contains("go") {
        return Some("Go/API");
    }

    match port {
        3000 => Some("Web/React/Next"),
        5173 => Some("Vite/Frontend"),
        8080 => Some("HTTP/Alt"),
        8000 => Some("API/Dev"),
        4000 => Some("GraphQL/API"),
        5432 => Some("PostgreSQL"),
        3306 => Some("MySQL"),
        6379 => Some("Redis"),
        27017 => Some("MongoDB"),
        9200 => Some("Elasticsearch"),
        19000..=19006 => Some("Expo/Mobile"),
        8081 => Some("Metro/Expo"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_infer_dev_tag() {
        assert_eq!(infer_dev_tag(5432, None), Some("PostgreSQL"));
        assert_eq!(infer_dev_tag(3000, Some("node.exe")), Some("Node/JS"));
        assert_eq!(infer_dev_tag(9999, Some("mysqld.exe")), Some("MySQL"));
        assert_eq!(infer_dev_tag(12345, None), None);
    }
}
