//! Basic usage example demonstrating simple queries.
//!
//! # Usage
//!
//! ```bash
//! export RUNPOD_API_KEY="your-api-key-here"
//! cargo run --example basic_usage
//! ```

use runpod_sdk::model::{ListEndpointsQuery, ListPodsQuery, ListTemplatesQuery};
use runpod_sdk::service::{PodsService, ServerlessService, TemplatesService};
use runpod_sdk::{Result, RunpodClient};

#[tokio::main]
async fn main() -> Result<()> {
    let client = RunpodClient::from_env()?;

    // List all pods, following the pagination cursor
    let mut query = ListPodsQuery::default();
    let mut count = 0;
    loop {
        let page = client.list_pods(query.clone()).await?;
        count += page.pods.len();
        match page.pagination.next_cursor {
            Some(cursor) if page.pagination.has_next_page => query.cursor = Some(cursor),
            _ => break,
        }
    }
    println!("Found {count} pods");

    // List serverless endpoints (first page)
    let endpoints = client.list_endpoints(ListEndpointsQuery::default()).await?;
    println!("Found {} endpoints", endpoints.endpoints.len());

    // List templates (first page)
    let templates = client.list_templates(ListTemplatesQuery::default()).await?;
    println!("Found {} templates", templates.templates.len());

    Ok(())
}
