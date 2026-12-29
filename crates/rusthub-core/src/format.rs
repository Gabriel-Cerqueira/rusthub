//! Formatadores reutilizáveis para tamanhos em bytes e idades relativas.

use chrono::{DateTime, Local};

/// Formata uma quantidade de bytes em texto legível (ex.: `"500 B"`, `"1.0 KB"`, `"3.00 GB"`).
pub fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if bytes >= TB {
        format!("{:.2} TB", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{bytes} B")
    }
}

/// Formata um timestamp opcional como idade relativa curta (ex.: `"2h ago"`, `"yesterday"`, `"3mo ago"`).
pub fn format_age(date: Option<DateTime<Local>>) -> String {
    match date {
        Some(d) => {
            let now = Local::now();
            let duration = now.signed_duration_since(d);
            let days = duration.num_days();

            if days <= 0 {
                let hours = duration.num_hours();
                if hours <= 0 {
                    let mins = duration.num_minutes();
                    if mins <= 0 {
                        "just now".to_string()
                    } else {
                        format!("{mins}m ago")
                    }
                } else {
                    format!("{hours}h ago")
                }
            } else if days == 1 {
                "yesterday".to_string()
            } else if days < 30 {
                format!("{days}d ago")
            } else if days < 365 {
                format!("{}mo ago", days / 30)
            } else {
                format!("{}y ago", days / 365)
            }
        }
        None => "unknown".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(500), "500 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MB");
        assert_eq!(format_bytes(142 * 1024 * 1024 + 512 * 1024), "142.5 MB");
        assert_eq!(format_bytes(3 * 1024 * 1024 * 1024), "3.00 GB");
        assert_eq!(format_bytes(2 * 1024 * 1024 * 1024 * 1024), "2.00 TB");
    }

    #[test]
    fn test_format_age() {
        assert_eq!(format_age(None), "unknown");
        let now = Local::now();
        assert_eq!(format_age(Some(now)), "just now");
        assert_eq!(format_age(Some(now - Duration::minutes(15))), "15m ago");
        assert_eq!(format_age(Some(now - Duration::hours(3))), "3h ago");
        assert_eq!(format_age(Some(now - Duration::days(1))), "yesterday");
        assert_eq!(format_age(Some(now - Duration::days(10))), "10d ago");
        assert_eq!(format_age(Some(now - Duration::days(90))), "3mo ago");
        assert_eq!(format_age(Some(now - Duration::days(400))), "1y ago");
    }
}
