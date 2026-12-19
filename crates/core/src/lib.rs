//! Filesystem operations shared by SoulForge clients.
use std::{fs, io, path::Path};

pub mod contracts;
pub mod project;
pub mod store;

/// Reserve a new local workspace. Never adopt or modify an existing directory.
pub fn init_workspace(root: &Path) -> io::Result<()> {
    fs::create_dir(root)?;
    let projects = root.join("projects");
    if let Err(error) = fs::create_dir(&projects) {
        let _ = fs::remove_dir(root);
        return Err(error);
    }
    if let Err(error) = fs::create_dir(root.join("artifacts")) {
        // Only roll back empty directories we created.
        let _ = fs::remove_dir(projects);
        let _ = fs::remove_dir(root);
        return Err(error);
    }
    Ok(())
}
