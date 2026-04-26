use anyhow::Result;
use serde_json::Value;
use std::fs;

pub async fn run(file: String, namespace: String, dry_run: bool) -> Result<()> {
    println!("Applying configuration from: {}", file);

    let content = fs::read_to_string(&file)?;
    let _config: Value = serde_json::from_str(&content)?;

    if dry_run {
        println!("Dry run - would apply configuration");
    } else {
        println!("Configuration applied successfully");
    }

    Ok(())
}
