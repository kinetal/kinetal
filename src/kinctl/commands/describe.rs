use anyhow::Result;
use reqwest::Client;
use serde_json::Value;

pub async fn run(server_url: String, resource_type: String, name: String, namespace: String) -> Result<()> {
    println!("Describing resource: {}/{}", resource_type, name);

    let client = Client::new();
    let url = format!("{}/api/v1/namespaces/{}/{}",
        server_url,
        namespace,
        name
    );

    let response: Value = client.get(&url).send().await?.json().await?;

    println!("{}", serde_json::to_string_pretty(&response)?);

    Ok(())
}