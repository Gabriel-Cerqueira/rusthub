use std::path::Path;

pub use rusthub_fs::FolderStats;

pub fn calculate_folder_stats(path: &Path) -> FolderStats {
    rusthub_fs::folder_stats(path)
}
