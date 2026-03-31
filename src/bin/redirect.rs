use aws_sdk_dynamodb::types::AttributeValue;
use lambda_http::{
    http::StatusCode, run, service_fn, tracing, Body, Error, Request, RequestExt, Response,
};
use url_shortener::{get_dynamo_client, get_table_name};

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    run(service_fn(handler)).await
}

async fn handler(event: Request) -> Result<Response<Body>, Error> {
    let code = match event
        .path_parameters_ref()
        .and_then(|params| params.first("code"))
    {
        Some(c) => c,
        None => {
            return Ok(Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .body("Missing code parameter".into())?);
        }
    };

    let client = get_dynamo_client().await;

    let result = client
        .get_item()
        .table_name(get_table_name())
        .key("code", AttributeValue::S(code.to_string()))
        .send()
        .await?;

    match result.item {
        Some(item) => match item.get("url") {
            Some(AttributeValue::S(url)) => Ok(Response::builder()
                .status(StatusCode::FOUND)
                .header("Location", url)
                .body(Body::Empty)?),
            _ => Ok(Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body("URL not found".into())?),
        },
        None => Ok(Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body("Code not found".into())?),
    }
}
