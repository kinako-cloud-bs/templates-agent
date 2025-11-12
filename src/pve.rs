use std::path::PathBuf;

pub fn is_vmid_used(vmid: i32) -> bool {
    let path = PathBuf::from("/etc/pve/qemu-server/");
    let file_path = path.join(format!("{}.conf", vmid));
    file_path.exists()
}