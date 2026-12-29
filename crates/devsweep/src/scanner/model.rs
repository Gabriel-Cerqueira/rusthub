//! Modelos de dados do scanner de projetos e artefatos do DevSweep.

use chrono::{DateTime, Local};
use serde::Serialize;
use std::fmt;
use std::path::PathBuf;

pub use rusthub_core::format::{format_age, format_bytes};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum Ecosystem {
    Rust,
    Node,
    Python,
    GradleJava,
    DotNet,
    CppCmake,
    FlutterDart,
    Elixir,
    PhpComposer,
}

impl Ecosystem {
    pub fn as_str(&self) -> &'static str {
        match self {
            Ecosystem::Rust => "Rust",
            Ecosystem::Node => "Node / JS",
            Ecosystem::Python => "Python",
            Ecosystem::GradleJava => "Java / Gradle",
            Ecosystem::DotNet => ".NET / C#",
            Ecosystem::CppCmake => "C / C++",
            Ecosystem::FlutterDart => "Flutter / Dart",
            Ecosystem::Elixir => "Elixir",
            Ecosystem::PhpComposer => "PHP / Composer",
        }
    }

    pub fn badge(&self) -> &'static str {
        match self {
            Ecosystem::Rust => "[Rust]",
            Ecosystem::Node => "[Node]",
            Ecosystem::Python => "[Py]",
            Ecosystem::GradleJava => "[Java]",
            Ecosystem::DotNet => "[.NET]",
            Ecosystem::CppCmake => "[C/C++]",
            Ecosystem::FlutterDart => "[Dart]",
            Ecosystem::Elixir => "[Elixir]",
            Ecosystem::PhpComposer => "[PHP]",
        }
    }
}

impl fmt::Display for Ecosystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ArtifactFolder {
    pub name: String,
    pub full_path: PathBuf,
    pub size_bytes: u64,
    pub file_count: usize,
    pub last_modified: Option<DateTime<Local>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectInfo {
    pub id: String,
    pub name: String,
    pub root_path: PathBuf,
    pub ecosystem: Ecosystem,
    pub artifacts: Vec<ArtifactFolder>,
    pub total_size_bytes: u64,
    pub last_modified: Option<DateTime<Local>>,
}

impl ProjectInfo {
    pub fn new(
        name: String,
        root_path: PathBuf,
        ecosystem: Ecosystem,
        artifacts: Vec<ArtifactFolder>,
    ) -> Self {
        let total_size_bytes = artifacts.iter().map(|a| a.size_bytes).sum();
        let last_modified = artifacts.iter().filter_map(|a| a.last_modified).max();
        let id = format!("{}:{}", ecosystem.as_str(), root_path.display());

        Self {
            id,
            name,
            root_path,
            ecosystem,
            artifacts,
            total_size_bytes,
            last_modified,
        }
    }

    pub fn recalculate_totals(&mut self) {
        self.total_size_bytes = self.artifacts.iter().map(|a| a.size_bytes).sum();
        self.last_modified = self.artifacts.iter().filter_map(|a| a.last_modified).max();
    }
}

#[derive(Debug, Clone)]
pub enum ScanMessage {
    Started {
        root: PathBuf,
    },
    ScanningDirectory(PathBuf),
    ProjectFound(Box<ProjectInfo>),
    Finished {
        total_projects: usize,
        total_bytes: u64,
        elapsed_millis: u128,
    },
    #[allow(dead_code)]
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    Size,
    Age,
    Name,
    Ecosystem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}
