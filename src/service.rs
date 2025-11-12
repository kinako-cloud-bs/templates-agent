use serde::{Deserialize, Serialize};
use std::fs;

use crate::installer;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Template {
    pub name: String,
    pub vmid: i32,
    pub link: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Group {
    pub name: String,
    pub templates: Vec<Template>,
}

async fn request_templates(base_url: &str) -> anyhow::Result<Vec<Group>> {
    let url = if base_url.ends_with('/') {
        base_url.trim_end_matches('/').to_string()
    } else {
        base_url.to_string()
    };
    let response = reqwest::get(url + "/api/agent/templates")
        .await
        .expect("Failed to fetch images")
        .json::<Vec<Group>>()
        .await
        .expect("Failed to parse images");

    Ok(response)
}

fn save_md5(md5: &str) -> std::io::Result<()> {
    fs::write("./md5", md5)
}

pub async fn service(url: &str, storage: &str) {
    let tmp_dir = tempfile::tempdir().unwrap();
    let tmp_path = tmp_dir.path();

    let groups = request_templates(url).await.unwrap();

    // Groups MD5
    let groups_md5_path = tmp_path.join("groups_md5.json");
    let groups_md5_file = fs::File::create(&groups_md5_path).unwrap();
    serde_json::to_writer_pretty(&groups_md5_file, &groups).unwrap();
    let groups_md5 = format!("{:x}", md5::compute(fs::read(&groups_md5_path).unwrap()));

    // Last MD5
    let last_md5 = fs::read_to_string("./md5").unwrap_or_default();

    if last_md5 != groups_md5 {
        let _ = installer::download_and_install(tmp_path, storage, groups).await;
    }

    save_md5(&groups_md5).unwrap();

    tmp_dir.close().unwrap();
}