use aws_config::BehaviorVersion;
use aws_sdk_dynamodb::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct UrlRecord {
    pub code: String,
    pub url: String,
}

pub async fn get_dynamo_client() -> Client {
    let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
    Client::new(&config)
}

pub fn get_table_name() -> String {
    std::env::var("TABLE_NAME").unwrap_or_else(|_| "url_shortener".to_string())
}
