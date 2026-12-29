//! Adaptador nativo Windows usando IP Helper API (`windows-sys`) e `sysinfo`.
//!
//! Este é o único módulo do workspace autorizado a utilizar `unsafe` para FFI Win32.

#![allow(unsafe_code)]

use crate::domain::{PortEntry, PortState, ProcessInfo, Protocol};
use crate::error::PortGuardError;
use crate::platform::traits::{PortScanner, ProcessController};
use std::net::Ipv4Addr;
use sysinfo::{Pid, ProcessesToUpdate, System};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_INSUFFICIENT_BUFFER, FALSE, GetLastError, NO_ERROR,
};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCPROW_OWNER_PID, MIB_UDPROW_OWNER_PID,
    TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
};
use windows_sys::Win32::Networking::WinSock::AF_INET;
use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};

const MAX_BUFFER_RETRIES: usize = 3;

#[inline]
fn parse_port(raw_port: u32) -> u16 {
    u16::from_be((raw_port & 0xFFFF) as u16)
}

fn parse_tcp_state(state: u32) -> PortState {
    match state {
        2 => PortState::Listening,
        5 => PortState::Established,
        8 => PortState::CloseWait,
        11 => PortState::TimeWait,
        other => PortState::Other(format!("STATE_{other}")),
    }
}

/// Scanner de portas baseado na Windows IP Helper API.
#[derive(Debug, Default)]
pub struct WindowsPortScanner;

impl WindowsPortScanner {
    pub fn new() -> Self {
        Self
    }

    fn scan_tcp_ipv4() -> Result<Vec<PortEntry>, PortGuardError> {
        let mut buffer_size: u32 = 0;

        // SAFETY: chamada de dimensionamento com ponteiro nulo conforme contrato da Win32 API.
        unsafe {
            let _ = GetExtendedTcpTable(
                std::ptr::null_mut(),
                &mut buffer_size,
                0,
                AF_INET as u32,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            );
        }

        if buffer_size == 0 {
            return Ok(Vec::new());
        }

        // Vec<u8> explícito garante passo em bytes (sem anotação, cast::<u32>() inferiria Vec<u32>).
        let mut buffer: Vec<u8> = Vec::new();
        let mut succeeded = false;

        for _ in 0..MAX_BUFFER_RETRIES {
            buffer.resize(buffer_size as usize, 0);

            // SAFETY: `buffer` possui exatamente `buffer_size` bytes graváveis.
            let result = unsafe {
                GetExtendedTcpTable(
                    buffer.as_mut_ptr().cast(),
                    &mut buffer_size,
                    0,
                    AF_INET as u32,
                    TCP_TABLE_OWNER_PID_ALL,
                    0,
                )
            };

            if result == NO_ERROR {
                succeeded = true;
                break;
            }
            if result != ERROR_INSUFFICIENT_BUFFER {
                return Err(PortGuardError::Win32Api {
                    api: "GetExtendedTcpTable",
                    code: result,
                });
            }
        }

        if !succeeded {
            return Err(PortGuardError::Win32Api {
                api: "GetExtendedTcpTable",
                code: ERROR_INSUFFICIENT_BUFFER,
            });
        }

        let header_size = std::mem::size_of::<u32>();
        if buffer.len() < header_size {
            return Ok(Vec::new());
        }

        // SAFETY: `buffer` contém ao menos `size_of::<u32>()` bytes.
        let num_entries =
            unsafe { std::ptr::read_unaligned(buffer.as_ptr().cast::<u32>()) } as usize;
        let max_entries =
            (buffer.len() - header_size) / std::mem::size_of::<MIB_TCPROW_OWNER_PID>();
        let safe_count = num_entries.min(max_entries);

        let mut entries = Vec::with_capacity(safe_count);
        for i in 0..safe_count {
            let offset = header_size + i * std::mem::size_of::<MIB_TCPROW_OWNER_PID>();
            // SAFETY: `offset + size_of::<MIB_TCPROW_OWNER_PID>() <= buffer.len()` garantido por `safe_count`.
            let row = unsafe {
                std::ptr::read_unaligned(buffer.as_ptr().add(offset).cast::<MIB_TCPROW_OWNER_PID>())
            };
            let port = parse_port(row.dwLocalPort);
            let state = parse_tcp_state(row.dwState);
            let ip = Ipv4Addr::from(u32::from_be(row.dwLocalAddr)).to_string();
            entries.push(PortEntry::new(
                port,
                Protocol::Tcp,
                state,
                ip,
                row.dwOwningPid,
                None,
            ));
        }

        Ok(entries)
    }

    fn scan_udp_ipv4() -> Result<Vec<PortEntry>, PortGuardError> {
        let mut buffer_size: u32 = 0;

        // SAFETY: chamada de dimensionamento com ponteiro nulo conforme contrato da Win32 API.
        unsafe {
            let _ = GetExtendedUdpTable(
                std::ptr::null_mut(),
                &mut buffer_size,
                0,
                AF_INET as u32,
                UDP_TABLE_OWNER_PID,
                0,
            );
        }

        if buffer_size == 0 {
            return Ok(Vec::new());
        }

        // Vec<u8> explícito garante passo em bytes (sem anotação, cast::<u32>() inferiria Vec<u32>).
        let mut buffer: Vec<u8> = Vec::new();
        let mut succeeded = false;

        for _ in 0..MAX_BUFFER_RETRIES {
            buffer.resize(buffer_size as usize, 0);

            // SAFETY: `buffer` possui exatamente `buffer_size` bytes graváveis.
            let result = unsafe {
                GetExtendedUdpTable(
                    buffer.as_mut_ptr().cast(),
                    &mut buffer_size,
                    0,
                    AF_INET as u32,
                    UDP_TABLE_OWNER_PID,
                    0,
                )
            };

            if result == NO_ERROR {
                succeeded = true;
                break;
            }
            if result != ERROR_INSUFFICIENT_BUFFER {
                return Err(PortGuardError::Win32Api {
                    api: "GetExtendedUdpTable",
                    code: result,
                });
            }
        }

        if !succeeded {
            return Err(PortGuardError::Win32Api {
                api: "GetExtendedUdpTable",
                code: ERROR_INSUFFICIENT_BUFFER,
            });
        }

        let header_size = std::mem::size_of::<u32>();
        if buffer.len() < header_size {
            return Ok(Vec::new());
        }

        // SAFETY: `buffer` contém ao menos `size_of::<u32>()` bytes.
        let num_entries =
            unsafe { std::ptr::read_unaligned(buffer.as_ptr().cast::<u32>()) } as usize;
        let max_entries =
            (buffer.len() - header_size) / std::mem::size_of::<MIB_UDPROW_OWNER_PID>();
        let safe_count = num_entries.min(max_entries);

        let mut entries = Vec::with_capacity(safe_count);
        for i in 0..safe_count {
            let offset = header_size + i * std::mem::size_of::<MIB_UDPROW_OWNER_PID>();
            // SAFETY: `offset + size_of::<MIB_UDPROW_OWNER_PID>() <= buffer.len()` garantido por `safe_count`.
            let row = unsafe {
                std::ptr::read_unaligned(buffer.as_ptr().add(offset).cast::<MIB_UDPROW_OWNER_PID>())
            };
            let port = parse_port(row.dwLocalPort);
            let ip = Ipv4Addr::from(u32::from_be(row.dwLocalAddr)).to_string();
            entries.push(PortEntry::new(
                port,
                Protocol::Udp,
                PortState::Listening,
                ip,
                row.dwOwningPid,
                None,
            ));
        }

        Ok(entries)
    }
}

impl PortScanner for WindowsPortScanner {
    fn scan_all(&self) -> Result<Vec<PortEntry>, PortGuardError> {
        let mut all_ports = Self::scan_tcp_ipv4()?;
        all_ports.extend(Self::scan_udp_ipv4()?);
        all_ports.sort_by(|a, b| {
            a.port
                .cmp(&b.port)
                .then_with(|| a.protocol.cmp(&b.protocol))
        });
        Ok(all_ports)
    }
}

/// Gerenciador de processos usando `sysinfo` para leitura e Win32 `TerminateProcess` para encerramento.
pub struct WindowsProcessController {
    sys: System,
}

impl WindowsProcessController {
    pub fn new() -> Self {
        let mut sys = System::new();
        sys.refresh_processes(ProcessesToUpdate::All, true);
        Self { sys }
    }

    pub fn get_process_info(&self, pid: u32) -> Option<ProcessInfo> {
        let proc = self.sys.process(Pid::from_u32(pid))?;
        Some(ProcessInfo {
            pid,
            name: proc.name().to_string_lossy().to_string(),
            exe_path: proc.exe().map(|p| p.to_string_lossy().to_string()),
            memory_bytes: proc.memory(),
            cmd_args: proc
                .cmd()
                .iter()
                .map(|arg| arg.to_string_lossy().to_string())
                .collect(),
        })
    }
}

impl Default for WindowsProcessController {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessController for WindowsProcessController {
    fn enrich_ports(&mut self, ports: &mut [PortEntry]) {
        self.sys.refresh_processes(ProcessesToUpdate::All, true);

        for entry in ports.iter_mut() {
            if entry.pid > 0
                && let Some(info) = self.get_process_info(entry.pid)
            {
                entry.process = Some(info);
                entry.refresh_dev_tag();
            }
        }
    }

    fn kill_process(&self, pid: u32) -> Result<(), PortGuardError> {
        if pid == 0 {
            return Err(PortGuardError::SystemIdleProtected);
        }

        // SAFETY: `OpenProcess` devolve handle nulo em falha; quando válido,
        // `TerminateProcess` e `CloseHandle` operam sobre esse handle uma única vez.
        unsafe {
            let handle = OpenProcess(PROCESS_TERMINATE, FALSE, pid);
            if handle.is_null() {
                return Err(PortGuardError::Win32Api {
                    api: "OpenProcess",
                    code: GetLastError(),
                });
            }

            let success = TerminateProcess(handle, 1);
            let last_err = if success == 0 { GetLastError() } else { 0 };
            CloseHandle(handle);

            if success == 0 {
                return Err(PortGuardError::Win32Api {
                    api: "TerminateProcess",
                    code: last_err,
                });
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_windows_scan_and_process_lookup() {
        let scanner = WindowsPortScanner::new();
        let entries = scanner.scan_all().expect("Win32 port scan must succeed");
        assert!(
            entries.iter().any(|e| e.protocol == Protocol::Tcp
                && e.state == PortState::Listening
                && e.port > 0),
            "expected at least one valid TCP LISTENING port"
        );
        assert!(
            entries
                .iter()
                .all(|e| !(e.protocol == Protocol::Udp && e.port == 0 && e.pid == 0)),
            "UDP entries must not contain zero-padded out-of-bounds rows"
        );

        let controller = WindowsProcessController::new();
        let current_pid = std::process::id();
        let info = controller.get_process_info(current_pid);
        assert!(info.is_some());
        assert_eq!(info.unwrap().pid, current_pid);
    }
}
