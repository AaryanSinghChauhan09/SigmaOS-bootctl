//! SigmaOS bootctl — bootloader entry management.
//!
//! Manages bootloader entries for systemd-boot, GRUB, and Syslinux.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BootctlError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("No supported bootloader detected")]
    NoBootloader,
    #[error("Command failed: {0}")]
    CommandFailed(String),
}

/// Bootloader type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BootloaderType {
    SystemdBoot,
    Grub,
    Syslinux,
}

/// Boot entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootEntry {
    /// Entry ID/name.
    pub id: String,
    /// Title.
    pub title: String,
    /// Kernel path.
    pub kernel: Option<String>,
    /// Initramfs path.
    pub initrd: Option<String>,
    /// Kernel options.
    pub options: Option<String>,
    /// EFI partition.
    pub efi: Option<String>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// Bootctl manager state.
pub struct BootctlManager {
    /// Detected bootloader.
    pub bootloader: Option<BootloaderType>,
    /// Boot entries directory.
    pub entries_dir: PathBuf,
    /// Bootloader config path.
    pub config_path: PathBuf,
    /// Boot entries.
    pub entries: HashMap<String, BootEntry>,
    /// State file path.
    pub state_path: PathBuf,
}

impl BootctlManager {
    /// Creates a new manager, detecting bootloader and loading state.
    pub fn new(state_path: PathBuf) -> Result<Self, BootctlError> {
        let mut bootloader = None;
        let mut entries_dir = PathBuf::from("/boot");
        let mut config_path = PathBuf::from("/boot/loader.conf");

        // Detect bootloader
        if PathBuf::from("/boot/EFI/systemd").exists() || PathBuf::from("/efi/EFI/systemd").exists()
        {
            bootloader = Some(BootloaderType::SystemdBoot);
            entries_dir = PathBuf::from("/boot/EFI/systemd");
            if !entries_dir.exists() {
                entries_dir = PathBuf::from("/efi/EFI/systemd");
            }
            config_path = entries_dir.join("loader.conf");
        } else if PathBuf::from("/boot/grub/grub.cfg").exists()
            || PathBuf::from("/boot/EFI/grub/grub.cfg").exists()
        {
            bootloader = Some(BootloaderType::Grub);
            entries_dir = PathBuf::from("/boot/grub");
            config_path = PathBuf::from("/boot/grub/grub.cfg");
        } else if PathBuf::from("/boot/syslinux.cfg").exists() {
            bootloader = Some(BootloaderType::Syslinux);
            entries_dir = PathBuf::from("/boot");
            config_path = PathBuf::from("/boot/syslinux.cfg");
        }

        let mut entries = HashMap::new();
        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                entries: Vec<BootEntry>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for e in p.entries {
                    entries.insert(e.id.clone(), e);
                }
            }
        }

        Ok(Self {
            bootloader,
            entries_dir,
            config_path,
            entries,
            state_path,
        })
    }

    /// Persists state to disk.
    pub fn save(&self) -> Result<(), BootctlError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            entries: Vec<&'a BootEntry>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            entries: self.entries.values().collect(),
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    /// Adds a boot entry.
    pub fn add_entry(&mut self, entry: BootEntry) -> Result<(), BootctlError> {
        let id = entry.id.clone();
        self.entries.insert(id.clone(), entry);
        Ok(())
    }

    /// Removes a boot entry.
    pub fn remove_entry(&mut self, id: &str) -> Result<(), BootctlError> {
        self.entries
            .remove(id)
            .ok_or_else(|| BootctlError::CommandFailed(format!("Entry not found: {}", id)))?;
        Ok(())
    }

    /// Gets a boot entry.
    pub fn get_entry(&self, id: &str) -> Option<&BootEntry> {
        self.entries.get(id)
    }

    /// Lists all boot entries.
    pub fn list_entries(&self) -> Vec<&BootEntry> {
        self.entries.values().collect()
    }

    /// Returns bootloader status information.
    pub fn status(&self) -> String {
        let mut info = String::new();
        info.push_str(&format!("Bootloader: {:?}\n", self.bootloader));
        info.push_str(&format!("Config: {}\n", self.config_path.display()));
        info.push_str(&format!("Entries: {}\n", self.entries_dir.display()));
        info.push_str(&format!("Entries count: {}\n", self.entries.len()));
        info
    }

    /// Sets default boot entry.
    pub fn set_default(&self, id: &str) -> Result<(), BootctlError> {
        if self.bootloader != Some(BootloaderType::SystemdBoot) {
            return Err(BootctlError::CommandFailed(
                "Only systemd-boot supports setting default via this tool".into(),
            ));
        }
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = format!("default {}\ntimeout 5\n", id);
        fs::write(&self.config_path, content)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("bootctl.json");
        let mgr = BootctlManager::new(path).unwrap();
        assert_eq!(mgr.entries.len(), 0);
    }

    #[test]
    fn test_entry_creation() {
        let entry = BootEntry {
            id: "sigmaos".to_string(),
            title: "SigmaOS".to_string(),
            kernel: Some("/boot/vmlinuz".to_string()),
            initrd: Some("/boot/initramfs.img".to_string()),
            options: Some("quiet".to_string()),
            efi: None,
            created_at: Utc::now(),
        };
        assert_eq!(entry.id, "sigmaos");
        assert_eq!(entry.title, "SigmaOS");
    }

    #[test]
    fn test_add_and_remove_entry() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("bootctl.json");
        let mut mgr = BootctlManager::new(path).unwrap();
        let entry = BootEntry {
            id: "test".to_string(),
            title: "Test".to_string(),
            kernel: None,
            initrd: None,
            options: None,
            efi: None,
            created_at: Utc::now(),
        };
        mgr.add_entry(entry).unwrap();
        assert_eq!(mgr.entries.len(), 1);
        mgr.remove_entry("test").unwrap();
        assert_eq!(mgr.entries.len(), 0);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("bootctl.json");
        let mut mgr = BootctlManager::new(path.clone()).unwrap();
        let entry = BootEntry {
            id: "test".to_string(),
            title: "Test".to_string(),
            kernel: None,
            initrd: None,
            options: None,
            efi: None,
            created_at: Utc::now(),
        };
        mgr.add_entry(entry).unwrap();
        mgr.save().unwrap();

        let loaded = BootctlManager::new(path).unwrap();
        assert_eq!(loaded.entries.len(), 1);
    }

    #[test]
    fn test_remove_nonexistent_entry() {
        // Arrange
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("bootctl.json");
        let mut mgr = BootctlManager::new(path).unwrap();
        // Act
        let result = mgr.remove_entry("nonexistent");
        // Assert
        assert!(result.is_err());
    }

    #[test]
    fn test_get_entry() {
        // Arrange
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("bootctl.json");
        let mut mgr = BootctlManager::new(path).unwrap();
        let entry = BootEntry {
            id: "test".to_string(),
            title: "Test".to_string(),
            kernel: Some("/boot/vmlinuz".to_string()),
            initrd: None,
            options: None,
            efi: None,
            created_at: Utc::now(),
        };
        mgr.add_entry(entry).unwrap();
        // Act
        let found = mgr.get_entry("test");
        // Assert
        assert!(found.is_some());
        assert_eq!(found.unwrap().title, "Test");
    }

    #[test]
    fn test_list_entries() {
        // Arrange
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("bootctl.json");
        let mut mgr = BootctlManager::new(path).unwrap();
        let entry1 = BootEntry {
            id: "entry1".to_string(),
            title: "Entry 1".to_string(),
            kernel: None,
            initrd: None,
            options: None,
            efi: None,
            created_at: Utc::now(),
        };
        let entry2 = BootEntry {
            id: "entry2".to_string(),
            title: "Entry 2".to_string(),
            kernel: None,
            initrd: None,
            options: None,
            efi: None,
            created_at: Utc::now(),
        };
        mgr.add_entry(entry1).unwrap();
        mgr.add_entry(entry2).unwrap();
        // Act
        let entries = mgr.list_entries();
        // Assert
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn test_status_output() {
        // Arrange
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("bootctl.json");
        let mgr = BootctlManager::new(path).unwrap();
        // Act
        let status = mgr.status();
        // Assert
        assert!(status.contains("Bootloader"));
        assert!(status.contains("Config"));
        assert!(status.contains("Entries count"));
    }

    #[test]
    fn test_bootloader_type_values() {
        // Arrange / Assert
        assert_eq!(BootloaderType::SystemdBoot, BootloaderType::SystemdBoot);
        assert_eq!(BootloaderType::Grub, BootloaderType::Grub);
        assert_eq!(BootloaderType::Syslinux, BootloaderType::Syslinux);
    }
}
