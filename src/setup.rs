use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use dialoguer::Input;

pub fn get_storage_location() -> String {
    let location = Input::new()
        .with_prompt("Please enter the storage volume that you want to import the templates into")
        .default("local-lvm".into())
        .interact_text()
        .unwrap();

    location
}

pub fn add_service(url: &str, storage: &str) {
    let name = env!("CARGO_PKG_NAME").replace('_', "-");
    let wd = "/opt/template-agent";
    let es = format!("{}/{} --service {} {}", wd, name, url, storage);

    let content = format!(
        "[Unit]\nDescription={}\n\n[Service]\nType=simple\nWorkingDirectory={}\nExecStart={}\nRestart=always\nRestartSec=5\nStartLimitInterval=3\nRestartPreventExitStatus=137\n \n[Install]\nWantedBy=multi-user.target\n",
        name, wd, es
    );

    let service_path = format!("/etc/systemd/system/{}.service", name);
    match fs::write(&service_path, content) {
        Ok(_) => println!("Wrote systemd unit to {}", service_path),
        Err(e) => {
            if e.kind() == ErrorKind::PermissionDenied {
                eprintln!(
                    "Permission denied writing {}. Try running with elevated privileges (e.g., sudo).",
                    service_path
                );
            } else {
                eprintln!("Failed to write {}: {}", service_path, e);
            }
            return;
        }
    }

    let _ = Command::new("systemctl").arg("daemon-reload").status();
    let _ = Command::new("systemctl")
        .args(["enable", "--now", &format!("{}.service", name)])
        .status();
    let _ = Command::new("systemctl")
        .args(["start", &format!("{}.service", name)])
        .status();
}

pub fn move_self() -> std::io::Result<()> {
    let current_exe: PathBuf = env::current_exe()?;
    let target_dir = Path::new("/opt/template-agent");

    if let Err(e) = fs::create_dir_all(target_dir) {
        if e.kind() == ErrorKind::PermissionDenied {
            eprintln!(
                "Permission denied creating {}. Try running with elevated privileges (e.g., sudo).",
                target_dir.display()
            );
        }
        return Err(e);
    }

    let file_name = current_exe
        .file_name()
        .unwrap_or_else(|| OsStr::new("template-agent"));
    let target_path = target_dir.join(file_name);

    if current_exe == target_path {
        println!("Already installed at {}", target_path.display());
        return Ok(());
    }
 
    match fs::rename(&current_exe, &target_path) {
        Ok(_) => {
            Ok(())
        }
        Err(err) => {
            if err.raw_os_error() == Some(18) {
                fs::copy(&current_exe, &target_path)?;
                let _ = fs::remove_file(&current_exe);
                println!("Installed to {} (copied across devices)", target_path.display());
                Ok(())
            } else {
                if err.kind() == ErrorKind::PermissionDenied {
                    eprintln!(
                        "Permission denied moving to {}. Try running with elevated privileges (e.g., sudo).",
                        target_path.display()
                    );
                }
                Err(err)
            }
        }
    }
}
