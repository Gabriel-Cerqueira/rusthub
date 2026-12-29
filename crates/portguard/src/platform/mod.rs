//! Seleção de implementação de plataforma (`windows` nativo ou fallback genérico).

pub mod traits;

#[cfg(windows)]
pub mod windows;

pub use traits::{PortScanner, ProcessController};

#[cfg(windows)]
pub type DefaultPortScanner = windows::WindowsPortScanner;

#[cfg(windows)]
pub type DefaultProcessController = windows::WindowsProcessController;

#[cfg(not(windows))]
mod fallback {
    use crate::domain::PortEntry;
    use crate::error::PortGuardError;
    use crate::platform::traits::{PortScanner, ProcessController};
    use sysinfo::{Pid, ProcessesToUpdate, System};

    #[derive(Debug, Default)]
    pub struct UnsupportedScanner;

    impl PortScanner for UnsupportedScanner {
        fn scan_all(&self) -> Result<Vec<PortEntry>, PortGuardError> {
            Err(PortGuardError::UnsupportedPlatform)
        }
    }

    pub struct SysinfoProcessController {
        sys: System,
    }

    impl Default for SysinfoProcessController {
        fn default() -> Self {
            let mut sys = System::new();
            sys.refresh_processes(ProcessesToUpdate::All, true);
            Self { sys }
        }
    }

    impl ProcessController for SysinfoProcessController {
        fn enrich_ports(&mut self, ports: &mut [PortEntry]) {
            self.sys.refresh_processes(ProcessesToUpdate::All, true);
            for entry in ports.iter_mut() {
                if let Some(proc) = self.sys.process(Pid::from_u32(entry.pid)) {
                    entry.process = Some(crate::domain::ProcessInfo {
                        pid: entry.pid,
                        name: proc.name().to_string_lossy().to_string(),
                        exe_path: proc.exe().map(|p| p.to_string_lossy().to_string()),
                        memory_bytes: proc.memory(),
                        cmd_args: proc
                            .cmd()
                            .iter()
                            .map(|a| a.to_string_lossy().to_string())
                            .collect(),
                    });
                    entry.refresh_dev_tag();
                }
            }
        }

        fn kill_process(&self, pid: u32) -> Result<(), PortGuardError> {
            if pid == 0 {
                return Err(PortGuardError::SystemIdleProtected);
            }
            let mut sys = System::new();
            sys.refresh_processes(ProcessesToUpdate::All, true);
            let proc = sys
                .process(Pid::from_u32(pid))
                .ok_or(PortGuardError::ProcessNotFound(pid))?;
            if proc.kill() {
                Ok(())
            } else {
                Err(PortGuardError::TerminationFailed(pid))
            }
        }
    }
}

#[cfg(not(windows))]
pub type DefaultPortScanner = fallback::UnsupportedScanner;

#[cfg(not(windows))]
pub type DefaultProcessController = fallback::SysinfoProcessController;
