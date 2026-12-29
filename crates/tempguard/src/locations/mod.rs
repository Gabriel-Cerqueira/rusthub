//! Contrato para resolução de locais temporários por plataforma (e fakes em testes).

pub mod windows;

use crate::domain::TempLocation;

/// Provedor de locais temporários descobertos no sistema operacional.
pub trait LocationProvider: Send + Sync {
    fn resolve_locations(&self) -> Vec<TempLocation>;
}

#[cfg(windows)]
pub type DefaultLocationProvider = windows::WindowsLocationProvider;

#[cfg(not(windows))]
#[derive(Debug, Default)]
pub struct UnsupportedLocationProvider;

#[cfg(not(windows))]
impl LocationProvider for UnsupportedLocationProvider {
    fn resolve_locations(&self) -> Vec<TempLocation> {
        Vec::new()
    }
}

#[cfg(not(windows))]
pub type DefaultLocationProvider = UnsupportedLocationProvider;
