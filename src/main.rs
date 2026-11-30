use chrono::Utc;
use sigmaos_bootctl::{BootEntry, BootctlManager};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/bootctl.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/bootctl.json"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  list                      List all boot entries");
        eprintln!("  status                    Show bootloader status");
        eprintln!("  add --title <t> --kernel <k> [options]");
        eprintln!("  remove <name>             Remove boot entry");
        eprintln!("  default <name>            Set default boot entry");
        eprintln!("  path                      Show state path");
        process::exit(1);
    }

    let mut mgr = BootctlManager::new(state_path())?;

    match args[1].as_str() {
        "list" => {
            println!("Bootloader: {:?}", mgr.bootloader);
            println!();
            for e in mgr.list_entries() {
                println!("  {} ({})", e.title, e.id);
                if let Some(k) = &e.kernel {
                    println!("    Kernel: {}", k);
                }
                if let Some(i) = &e.initrd {
                    println!("    Initrd: {}", i);
                }
                if let Some(o) = &e.options {
                    println!("    Options: {}", o);
                }
                println!();
            }
        }
        "status" => {
            println!("{}", mgr.status());
        }
        "add" => {
            let mut title = None;
            let mut kernel = None;
            let mut initrd = None;
            let mut options = None;
            let mut efi = None;

            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--title" => {
                        title = Some(args[i + 1].clone());
                        i += 2;
                    }
                    "--kernel" => {
                        kernel = Some(args[i + 1].clone());
                        i += 2;
                    }
                    "--initrd" => {
                        initrd = Some(args[i + 1].clone());
                        i += 2;
                    }
                    "--options" => {
                        options = Some(args[i + 1].clone());
                        i += 2;
                    }
                    "--efi" => {
                        efi = Some(args[i + 1].clone());
                        i += 2;
                    }
                    _ => {
                        eprintln!("Unknown option: {}", args[i]);
                        process::exit(1);
                    }
                }
            }

            let title = title.ok_or("add requires --title")?;
            let entry = BootEntry {
                id: title.clone().to_lowercase().replace(' ', "-"),
                title,
                kernel,
                initrd,
                options,
                efi,
                created_at: Utc::now(),
            };
            mgr.add_entry(entry)?;
            mgr.save()?;
            println!("Boot entry added");
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <name>", args[0]);
                process::exit(1);
            }
            mgr.remove_entry(&args[2])?;
            mgr.save()?;
            println!("Boot entry removed");
        }
        "default" => {
            if args.len() < 3 {
                eprintln!("Usage: {} default <name>", args[0]);
                process::exit(1);
            }
            mgr.set_default(&args[2])?;
            println!("Default entry set");
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
