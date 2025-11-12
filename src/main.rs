use std::env;

mod setup;
mod service;
mod installer;
mod pve;
mod downloader;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let service_flag = args.iter().any(|a| a == "--service");

    if service_flag {
        // Service Mode
        let svc_idx = args.iter().position(|a| a == "--service").unwrap_or(0);
        let positional = args.get(svc_idx + 1).cloned().unwrap_or_default();
        let storage = args.get(svc_idx + 2).cloned().unwrap_or_default();

        if positional.is_empty() {
            eprintln!("URL argument missing in service mode.");
            return;
        }
        if storage.is_empty() {
            eprintln!("Storage location argument missing in service mode.");
            return;
        }

        println!("Running in service mode with URL: {} and storage: {}", positional, storage);

        loop {
            service::service(&positional, &storage).await;
            tokio::time::sleep(std::time::Duration::from_secs(60*60)).await; // 1 Hour
        }
    } else {
        // Install Mode
        let positional = args.get(0).cloned().unwrap_or_default();
        if positional.is_empty() {
            eprintln!("Usage: {} <url>", env!("CARGO_PKG_NAME"));
            return;
        }
        let storage = setup::get_storage_location();

        setup::move_self().ok();
        setup::add_service(&positional, &storage);
        println!(
            "Installed. You can manage the service using: sudo systemctl {{start|stop|status}} {}",
            env!("CARGO_PKG_NAME").replace('_', "-")
        );
    }
}
