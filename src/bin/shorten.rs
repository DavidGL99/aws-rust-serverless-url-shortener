use aws_sdk_dynamodb::types::AttributeValue;
use lambda_http::{http::StatusCode, run, service_fn, tracing, Body, Error, Request, Response};
use serde::Deserialize;
use url_shortener::{get_dynamo_client, get_table_name};
use uuid::Uuid;

#[derive(Deserialize)]
struct ShortenRequest {
    url: String,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    run(service_fn(handler)).await
}

async fn handler(event: Request) -> Result<Response<Body>, Error> {
    let body = std::str::from_utf8(event.body())?;
    let shorten_request: ShortenRequest = serde_json::from_str(body)?;
    let code = Uuid::new_v4().to_string()[..6].to_string();

    let client = get_dynamo_client().await;

    client
        .put_item()
        .table_name(get_table_name())
        .item("url", AttributeValue::S(shorten_request.url))
        .item("code", AttributeValue::S(code.clone()))
        .send()
        .await?;

    let resp = Response::builder()
        .status(StatusCode::CREATED)
        .header("content-type", "application/json")
        .body(serde_json::json!({ "code": code }).to_string().into())?;

    Ok(resp)
}
