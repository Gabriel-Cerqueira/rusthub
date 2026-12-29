//! Resolução dos locais temporários e de cache no Windows via variáveis de ambiente.

use crate::domain::{LocationAccess, TempCategory, TempLocation};
use crate::guard::validate_root;
use crate::locations::LocationProvider;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Provedor padrão para Windows 10/11 usando variáveis de ambiente oficiais.
#[derive(Debug, Default)]
pub struct WindowsLocationProvider;

impl WindowsLocationProvider {
    pub fn new() -> Self {
        Self
    }
}

impl LocationProvider for WindowsLocationProvider {
    fn resolve_locations(&self) -> Vec<TempLocation> {
        let mut locations = Vec::new();

        // 1. Temp do usuário (%TEMP%)
        if let Some(temp) = env_path("TEMP").or_else(|| env_path("TMP")) {
            push_if_safe(
                &mut locations,
                TempLocation::new(TempCategory::UserTemp, "TEMP do usuário", temp),
            );
        }

        // 2. Temp do Windows (%SystemRoot%\Temp)
        if let Some(sys_root) = env_path("SystemRoot").or_else(|| env_path("WINDIR")) {
            push_if_safe(
                &mut locations,
                TempLocation::new(
                    TempCategory::SystemTemp,
                    "Windows Temp",
                    sys_root.join("Temp"),
                ),
            );
        }

        // 3. Locais sob %LOCALAPPDATA%
        if let Some(local_app) = env_path("LOCALAPPDATA") {
            push_if_safe(
                &mut locations,
                TempLocation::new(
                    TempCategory::CrashDumps,
                    "CrashDumps",
                    local_app.join("CrashDumps"),
                ),
            );

            push_if_safe(
                &mut locations,
                TempLocation::new(
                    TempCategory::Wer,
                    "WER (Usuário)",
                    local_app.join("Microsoft").join("Windows").join("WER"),
                ),
            );

            push_if_safe(
                &mut locations,
                TempLocation::new(
                    TempCategory::InetCache,
                    "INetCache",
                    local_app
                        .join("Microsoft")
                        .join("Windows")
                        .join("INetCache"),
                ),
            );

            push_if_safe(
                &mut locations,
                TempLocation::new(
                    TempCategory::Thumbnails,
                    "Miniaturas do Explorer",
                    local_app.join("Microsoft").join("Windows").join("Explorer"),
                )
                .with_name_prefix("thumbcache_"),
            );

            // Caches de navegadores Chromium (apenas pastas de cache, nunca cookies/sessões)
            let chromium_bases = [
                (
                    "Chrome",
                    local_app.join("Google").join("Chrome").join("User Data"),
                ),
                (
                    "Edge",
                    local_app.join("Microsoft").join("Edge").join("User Data"),
                ),
                (
                    "Brave",
                    local_app
                        .join("BraveSoftware")
                        .join("Brave-Browser")
                        .join("User Data"),
                ),
            ];
            for (browser_name, user_data_dir) in chromium_bases {
                collect_chromium_caches(&mut locations, browser_name, &user_data_dir);
            }

            // Firefox (Profiles\*\cache2)
            let firefox_profiles = local_app.join("Mozilla").join("Firefox").join("Profiles");
            collect_firefox_caches(&mut locations, &firefox_profiles);

            // Caches globais de dev
            push_if_safe(
                &mut locations,
                TempLocation::new(
                    TempCategory::DevCaches,
                    "npm-cache",
                    local_app.join("npm-cache"),
                ),
            );
            push_if_safe(
                &mut locations,
                TempLocation::new(
                    TempCategory::DevCaches,
                    "pip Cache",
                    local_app.join("pip").join("Cache"),
                ),
            );
            push_if_safe(
                &mut locations,
                TempLocation::new(
                    TempCategory::DevCaches,
                    "NuGet v3-cache",
                    local_app.join("NuGet").join("v3-cache"),
                ),
            );
        }

        // 4. Relatórios WER globais em %ProgramData%
        if let Some(program_data) = env_path("ProgramData") {
            let wer_base = program_data.join("Microsoft").join("Windows").join("WER");
            for sub in ["ReportArchive", "ReportQueue"] {
                push_if_safe(
                    &mut locations,
                    TempLocation::new(
                        TempCategory::Wer,
                        format!("WER ({sub})"),
                        wer_base.join(sub),
                    ),
                );
            }
        }

        locations
    }
}

fn collect_chromium_caches(
    locations: &mut Vec<TempLocation>,
    browser_name: &str,
    user_data_dir: &Path,
) {
    if !user_data_dir.is_dir() {
        return;
    }

    let Ok(entries) = fs::read_dir(user_data_dir) else {
        return;
    };

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let is_profile = name == "Default" || name.starts_with("Profile ");
        if !is_profile || !entry.path().is_dir() {
            continue;
        }

        for cache_dir in ["Cache", "Code Cache", "GPUCache"] {
            let candidate = entry.path().join(cache_dir);
            if candidate.exists() {
                push_if_safe(
                    locations,
                    TempLocation::new(
                        TempCategory::BrowserCache,
                        format!("{browser_name} ({name}/{cache_dir})"),
                        candidate,
                    ),
                );
            }
        }
    }
}

fn collect_firefox_caches(locations: &mut Vec<TempLocation>, profiles_dir: &Path) {
    if !profiles_dir.is_dir() {
        return;
    }

    let Ok(entries) = fs::read_dir(profiles_dir) else {
        return;
    };

    for entry in entries.flatten() {
        let cache2 = entry.path().join("cache2");
        if cache2.is_dir() {
            let prof_name = entry.file_name().to_string_lossy().to_string();
            push_if_safe(
                locations,
                TempLocation::new(
                    TempCategory::BrowserCache,
                    format!("Firefox ({prof_name}/cache2)"),
                    cache2,
                ),
            );
        }
    }
}

fn push_if_safe(locations: &mut Vec<TempLocation>, loc: TempLocation) {
    if validate_root(&loc.root).is_err() {
        return;
    }
    let access = probe_access(&loc.root);
    locations.push(loc.with_access(access));
}

/// Verifica acesso tentando abrir o diretório (mais fiel que checar token de admin).
pub fn probe_access(path: &Path) -> LocationAccess {
    if !path.exists() {
        return LocationAccess::Missing;
    }
    match fs::read_dir(path) {
        Ok(_) => LocationAccess::Accessible,
        Err(err) if err.kind() == ErrorKind::PermissionDenied => LocationAccess::RequiresAdmin,
        Err(_) => LocationAccess::Missing,
    }
}

fn env_path(key: &str) -> Option<PathBuf> {
    let val = std::env::var(key).ok()?;
    let trimmed = val.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(PathBuf::from(trimmed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_windows_provider_resolves_safe_locations() {
        let provider = WindowsLocationProvider::new();
        let locations = provider.resolve_locations();

        assert!(locations.iter().any(
            |l| l.category == TempCategory::UserTemp && l.access == LocationAccess::Accessible
        ));
        for loc in &locations {
            assert!(
                validate_root(&loc.root).is_ok(),
                "raiz insegura retornada pelo provider: {}",
                loc.root.display()
            );
        }
    }
}
