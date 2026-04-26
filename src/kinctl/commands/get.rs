use anyhow::Result;
use reqwest::Client;
use serde_json::Value;

pub async fn run(
    server_url: String,
    resource_type: String,
    name: Option<String>,
    namespace: String,
    _output: String,
) -> Result<()> {
    println!("Getting resource: {}", resource_type);

    let client = Client::new();
    let url = format!(
        "{}/api/v1/namespaces/{}/{}",
        server_url,
        namespace,
        name.as_deref().unwrap_or("")
    );

    let response: Value = client.get(&url).send().await?.json().await?;

    println!("{}", serde_json::to_string_pretty(&response)?);

    Ok(())
}
