//! Parser de argumentos e execucao nao interativa da CLI do PortGuard.

use crate::error::PortGuardError;
use crate::platform::{
    DefaultPortScanner, DefaultProcessController, PortScanner, ProcessController,
};
use anyhow::Result;
use clap::{Args, Subcommand};
use rusthub_core::prompt::confirm_prompt;

/// Argumentos componiveis tanto no binario standalone quanto no Hub `rusthub ports`.
#[derive(Args, Debug, Clone)]
pub struct PortGuardArgs {
    #[command(subcommand)]
    pub command: Option<PortGuardCommands>,

    /// Numero de porta para inspecao direta (ex.: `portguard 3000` ou `rusthub ports 3000`)
    pub direct_port: Option<u16>,
}

impl PortGuardArgs {
    /// Retorna `true` quando nenhum subcomando ou porta direta foi informado (deve abrir TUI).
    pub fn wants_tui(&self) -> bool {
        self.command.is_none() && self.direct_port.is_none()
    }
}

#[derive(Subcommand, Debug, Clone)]
pub enum PortGuardCommands {
    /// Lista portas ativas no host
    List {
        /// Exibe todas as conexoes em vez de apenas portas em LISTENING
        #[arg(short, long)]
        all: bool,
        /// Emite o resultado em formato JSON estruturado
        #[arg(long)]
        json: bool,
    },
    /// Inspeciona detalhes de uma porta especifica
    Inspect {
        /// Numero da porta a inspecionar
        port: u16,
        /// Emite o resultado em formato JSON estruturado
        #[arg(long)]
        json: bool,
    },
    /// Encerra o processo associado a uma porta
    Kill {
        /// Numero da porta a liberar
        port: u16,
        /// Encerra imediatamente sem prompt de confirmacao
        #[arg(short, long)]
        force: bool,
    },
}

/// Executa comandos CLI nao interativos usando os backends padrao da plataforma.
pub fn run(args: PortGuardArgs) -> Result<()> {
    let scanner = DefaultPortScanner::default();
    let mut controller = DefaultProcessController::default();
    run_with_backends(args, &scanner, &mut controller)
}

/// Executa comandos CLI injetando backends (util para testes deterministas).
pub fn run_with_backends(
    args: PortGuardArgs,
    scanner: &dyn PortScanner,
    controller: &mut dyn ProcessController,
) -> Result<()> {
    if let Some(port) = args.direct_port {
        return inspect_port(port, false, scanner, controller);
    }

    match args.command {
        Some(PortGuardCommands::List { all, json }) => list_ports(all, json, scanner, controller),
        Some(PortGuardCommands::Inspect { port, json }) => {
            inspect_port(port, json, scanner, controller)
        }
        Some(PortGuardCommands::Kill { port, force }) => {
            kill_port_process(port, force, scanner, controller)
        }
        None => Ok(()),
    }
}

fn list_ports(
    show_all: bool,
    json: bool,
    scanner: &dyn PortScanner,
    controller: &mut dyn ProcessController,
) -> Result<()> {
    let mut ports = if show_all {
        scanner.scan_all()?
    } else {
        scanner.scan_listening()?
    };

    controller.enrich_ports(&mut ports);

    if json {
        println!("{}", serde_json::to_string_pretty(&ports)?);
        return Ok(());
    }

    if ports.is_empty() {
        println!("No active ports found.");
        return Ok(());
    }

    println!(
        "{:<6} {:<6} {:<8} {:<20} {:<10} {:<15} STATE",
        "PORT", "PROTO", "PID", "PROCESS", "RAM", "TAG"
    );
    println!("{}", "-".repeat(80));

    for p in ports {
        let (name, ram) = match &p.process {
            Some(proc) => (proc.name.clone(), proc.formatted_memory()),
            None => ("-".to_string(), "-".to_string()),
        };
        let tag = p.dev_tag.unwrap_or("-");

        println!(
            "{:<6} {:<6} {:<8} {:<20} {:<10} {:<15} {}",
            p.port,
            p.protocol.to_string(),
            p.pid,
            name,
            ram,
            tag,
            p.state
        );
    }

    Ok(())
}

fn inspect_port(
    port: u16,
    json: bool,
    scanner: &dyn PortScanner,
    controller: &mut dyn ProcessController,
) -> Result<()> {
    let mut ports = scanner.scan_all()?;
    controller.enrich_ports(&mut ports);

    let matching: Vec<_> = ports.into_iter().filter(|p| p.port == port).collect();

    if json {
        println!("{}", serde_json::to_string_pretty(&matching)?);
        return Ok(());
    }

    if matching.is_empty() {
        println!("No process found on port {port}.");
        return Ok(());
    }

    println!("\n=== Port {port} ===");
    for p in matching {
        println!("* Protocol:    {}", p.protocol);
        println!("* State:       {}", p.state);
        println!("* Local IP:    {}", p.local_ip);
        println!("* PID:         {}", p.pid);

        if let Some(tag) = p.dev_tag {
            println!("* Dev Tag:     [{tag}]");
        }

        if let Some(proc) = &p.process {
            println!("* Process:     {}", proc.name);
            println!("* Memory:      {}", proc.formatted_memory());
            if let Some(exe) = &proc.exe_path {
                println!("* Path:        {exe}");
            }
            if !proc.cmd_args.is_empty() {
                println!("* Command:     {}", proc.cmd_args.join(" "));
            }
        }
        println!();
    }

    Ok(())
}

fn kill_port_process(
    port: u16,
    force: bool,
    scanner: &dyn PortScanner,
    controller: &mut dyn ProcessController,
) -> Result<()> {
    let mut ports = scanner.scan_all()?;
    controller.enrich_ports(&mut ports);

    let entry = ports
        .into_iter()
        .find(|p| p.port == port)
        .ok_or(PortGuardError::PortNotOccupied(port))?;

    let proc_name = entry
        .process
        .as_ref()
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "unknown".to_string());

    if !force {
        let prompt = format!(
            "Terminate process '{proc_name}' (PID {}) on port {port}?",
            entry.pid
        );
        if !confirm_prompt(&prompt)? {
            println!("Operation cancelled.");
            return Ok(());
        }
    }

    controller.kill_process(entry.pid)?;
    println!(
        "Process '{proc_name}' (PID {}) on port {port} terminated.",
        entry.pid
    );

    Ok(())
}
