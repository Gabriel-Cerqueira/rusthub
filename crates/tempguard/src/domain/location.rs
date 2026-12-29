//! Definição de locais concretos no disco vinculados a cada categoria.

use crate::domain::TempCategory;
use serde::Serialize;
use std::path::PathBuf;

/// Estado de acessibilidade de uma pasta raiz na máquina atual.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LocationAccess {
    /// Pasta existe e pode ser lida normalmente.
    Accessible,
    /// Pasta não existe neste sistema (normal para navegadores não instalados).
    Missing,
    /// Sistema operacional negou leitura (ex.: `C:\Windows\Temp` sem privilégio de admin).
    RequiresAdmin,
}

/// Local concreto no disco onde o scanner deve procurar itens temporários.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TempLocation {
    pub category: TempCategory,
    /// Rótulo curto do sublocal (ex.: `"Brave (Default)"`, `"npm-cache"`).
    pub label: String,
    /// Caminho raiz autorizado para varredura.
    pub root: PathBuf,
    /// Prefixo opcional de nome para locais compartilhados (ex.: `"thumbcache_"`).
    pub name_prefix: Option<String>,
    /// Status de acesso verificado por tentativa real de leitura.
    pub access: LocationAccess,
}

impl TempLocation {
    pub fn new(category: TempCategory, label: impl Into<String>, root: PathBuf) -> Self {
        Self {
            category,
            label: label.into(),
            root,
            name_prefix: None,
            access: LocationAccess::Accessible,
        }
    }

    pub fn with_name_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.name_prefix = Some(prefix.into());
        self
    }

    pub fn with_access(mut self, access: LocationAccess) -> Self {
        self.access = access;
        self
    }
}
