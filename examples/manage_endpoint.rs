//! Endpoint lifecycle management example.
//!
//! Demonstrates creating, updating, and deleting a serverless endpoint.
//!
//! # Usage
//!
//! ```bash
//! export RUNPOD_API_KEY="your-api-key-here"
//! cargo run --example manage_endpoint
//! ```

use runpod_sdk::model::{
    CreateEndpointRequest, EndpointScaling, EndpointType, EndpointWorkers, QueueDelayScaling,
    UpdateEndpointRequest,
};
use runpod_sdk::service::ServerlessService;
use runpod_sdk::{Result, RunpodClient};

#[tokio::main]
async fn main() -> Result<()> {
    let client = RunpodClient::from_env()?;

    // Create a new endpoint
    println!("Creating endpoint...");
    let create_input = CreateEndpointRequest {
        name: "test-endpoint".to_string(),
        r#type: EndpointType::Queue,
        scaling: EndpointScaling::QueueDelay(QueueDelayScaling { queue_delay: 4.0 }),
        template_id: Some("your-template-id".to_string()),
        workers: Some(EndpointWorkers {
            min: Some(0),
            max: Some(3),
            idle_timeout: None,
        }),
        args: None,
        cmd: None,
        entrypoint: None,
        disk: None,
        env: None,
        image: None,
        ports: None,
        registry: None,
        gpu: None,
        cpu: None,
        data_center_ids: None,
        flashboot: None,
        network_volumes: None,
        mounts: None,
        timeout: None,
    };

    let endpoint = client.create_endpoint(create_input).await?;
    println!("Created endpoint: {} ({})", endpoint.name, endpoint.id);

    // Update the endpoint
    println!("\nUpdating endpoint...");
    let update_input = UpdateEndpointRequest {
        name: Some("updated-test-endpoint".to_string()),
        workers: Some(EndpointWorkers {
            min: None,
            max: Some(5),
            idle_timeout: None,
        }),
        ..Default::default()
    };

    client.update_endpoint(&endpoint.id, update_input).await?;
    println!("Endpoint updated");

    // Delete the endpoint
    println!("\nDeleting endpoint...");
    client.delete_endpoint(&endpoint.id).await?;
    println!("Endpoint deleted");

    Ok(())
}
