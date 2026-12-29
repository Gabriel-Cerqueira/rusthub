//! Categorias suportadas pelo TempGuard na v1 e seus metadados de segurança.

use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// Categorias de arquivos temporários e caches suportadas pelo TempGuard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TempCategory {
    /// Pasta temporária do usuário atual (`%TEMP%`).
    UserTemp,
    /// Pasta temporária global do Windows (`%SystemRoot%\Temp`).
    SystemTemp,
    /// Despejos de memória de falhas locais (`%LOCALAPPDATA%\CrashDumps`).
    CrashDumps,
    /// Relatórios de erro do Windows (`WER`).
    Wer,
    /// Cache legado da Internet do Windows (`INetCache`).
    InetCache,
    /// Cache de miniaturas do Explorer (`thumbcache_*.db`).
    Thumbnails,
    /// Cache de navegadores (apenas cache, nunca cookies, histórico ou senhas).
    BrowserCache,
    /// Caches globais de gerenciadores de pacotes (`npm`, `pip`, `NuGet`).
    DevCaches,
}

/// Metadados estáticos exibidos na CLI e na TUI para cada categoria.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CategoryMeta {
    pub category: TempCategory,
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub requires_admin: bool,
    pub default_selected: bool,
    pub impact_note: Option<&'static str>,
}

/// Catálogo ordenado de todas as categorias da v1.
pub const ALL_CATEGORIES: &[TempCategory] = &[
    TempCategory::UserTemp,
    TempCategory::SystemTemp,
    TempCategory::CrashDumps,
    TempCategory::Wer,
    TempCategory::InetCache,
    TempCategory::Thumbnails,
    TempCategory::BrowserCache,
    TempCategory::DevCaches,
];

impl TempCategory {
    /// Retorna os metadados estáticos da categoria.
    pub fn meta(self) -> CategoryMeta {
        match self {
            TempCategory::UserTemp => CategoryMeta {
                category: self,
                id: "user-temp",
                label: "Temp do usuário",
                description: "Arquivos temporários do usuário atual (%TEMP%)",
                requires_admin: false,
                default_selected: true,
                impact_note: None,
            },
            TempCategory::SystemTemp => CategoryMeta {
                category: self,
                id: "system-temp",
                label: "Temp do Windows",
                description: "Arquivos temporários globais do sistema (%SystemRoot%\\Temp)",
                requires_admin: true,
                default_selected: true,
                impact_note: Some("Requer terminal como Administrador para leitura e exclusão"),
            },
            TempCategory::CrashDumps => CategoryMeta {
                category: self,
                id: "crash-dumps",
                label: "Crash dumps",
                description: "Despejos de memória gerados por falhas de aplicativos",
                requires_admin: false,
                default_selected: true,
                impact_note: None,
            },
            TempCategory::Wer => CategoryMeta {
                category: self,
                id: "wer",
                label: "Relatórios de erro",
                description: "Relatórios do Windows Error Reporting (WER)",
                requires_admin: false,
                default_selected: true,
                impact_note: None,
            },
            TempCategory::InetCache => CategoryMeta {
                category: self,
                id: "inet-cache",
                label: "Cache de internet legado",
                description: "Arquivos temporários do INetCache do Windows",
                requires_admin: false,
                default_selected: true,
                impact_note: None,
            },
            TempCategory::Thumbnails => CategoryMeta {
                category: self,
                id: "thumbnails",
                label: "Miniaturas",
                description: "Cache de miniaturas do Explorer (thumbcache_*.db)",
                requires_admin: false,
                default_selected: false,
                impact_note: Some(
                    "O Explorer recria as miniaturas automaticamente ao abrir pastas",
                ),
            },
            TempCategory::BrowserCache => CategoryMeta {
                category: self,
                id: "browser-cache",
                label: "Cache de navegadores",
                description: "Apenas cache (Chrome, Edge, Brave, Firefox); nunca cookies ou senhas",
                requires_admin: false,
                default_selected: false,
                impact_note: Some(
                    "Sites podem recarregar imagens na próxima visita; feche o navegador antes",
                ),
            },
            TempCategory::DevCaches => CategoryMeta {
                category: self,
                id: "dev-caches",
                label: "Caches globais de dev",
                description: "Caches globais de pacotes (npm-cache, pip, NuGet)",
                requires_admin: false,
                default_selected: false,
                impact_note: Some(
                    "Exige internet para baixar novamente pacotes não presentes nos projetos",
                ),
            },
        }
    }

    pub fn id(self) -> &'static str {
        self.meta().id
    }

    pub fn label(self) -> &'static str {
        self.meta().label
    }
}

impl fmt::Display for TempCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.label())
    }
}

impl FromStr for TempCategory {
    type Err = crate::error::TempGuardError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let normalized = raw.trim().to_lowercase();
        ALL_CATEGORIES
            .iter()
            .copied()
            .find(|cat| cat.id() == normalized)
            .ok_or_else(|| crate::error::TempGuardError::UnknownCategory(raw.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_category_roundtrip_and_defaults() {
        for &cat in ALL_CATEGORIES {
            let parsed: TempCategory = cat.id().parse().unwrap();
            assert_eq!(parsed, cat);
        }

        assert!(TempCategory::UserTemp.meta().default_selected);
        assert!(!TempCategory::BrowserCache.meta().default_selected);
        assert!(!TempCategory::DevCaches.meta().default_selected);
        assert!(TempCategory::DevCaches.meta().impact_note.is_some());
    }
}
