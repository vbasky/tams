//! Local TAMS mock server.
//!
//! Serves the main read endpoints with example data shaped from the
//! official OpenAPI examples so the client and CLI can be exercised
//! without an external store.
//!
//! Run:
//!   cargo run -p tams-mock
//! Then:
//!   TAMS_URL=http://127.0.0.1:4010 cargo run -p tams-cli -- service

use axum::{
    extract::Path,
    routing::get,
    Json, Router,
};
use serde_json::json;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/service", get(service))
        .route("/service/storage-backends", get(storage_backends))
        .route("/service/profiles", get(profiles))
        .route("/sources", get(sources))
        .route("/sources/:id", get(source))
        .route("/flows", get(flows))
        .route("/flows/:id", get(flow))
        .route("/flows/:id/segments", get(segments));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:4010")
        .await
        .expect("bind 4010");
    println!("tams-mock listening on http://127.0.0.1:4010");
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> Json<serde_json::Value> {
    Json(json!(["service", "flows", "sources", "flow-delete-requests"]))
}

async fn service() -> Json<serde_json::Value> {
    Json(json!({
        "name": "tams-mock",
        "description": "Local mock for the TAMS client",
        "type": "urn:x-tams:service.mock",
        "api_version": "8.2",
        "service_version": "tams-mock-0.1.0",
        "event_stream_mechanisms": [
            { "name": "webhooks" }
        ],
        "min_object_timeout": "600:0",
        "min_presigned_url_timeout": "610:0"
    }))
}

async fn storage_backends() -> Json<serde_json::Value> {
    Json(json!([
        {
            "id": "11111111-1111-1111-1111-111111111111",
            "label": "local-s3",
            "type": "s3"
        }
    ]))
}

async fn profiles() -> Json<serde_json::Value> {
    Json(json!([
        {
            "id": "22222222-2222-2222-2222-222222222222",
            "label": "H.264 video",
            "format": "urn:x-nmos:format:video",
            "codec": "video/h264"
        }
    ]))
}

async fn sources() -> Json<serde_json::Value> {
    Json(json!([
        {
            "id": "2aa143ac-0ab7-4d75-bc32-5c00c13d186f",
            "label": "bbb",
            "description": "Big Buck Bunny video",
            "created": "2008-05-27T18:51:00Z"
        },
        {
            "id": "7ba3fed1-3fd3-4f0e-8488-92c4ffe13838",
            "label": "bbb-audio",
            "description": "Big Buck Bunny audio",
            "created": "2008-05-27T18:51:00Z"
        }
    ]))
}

async fn source(Path(id): Path<Uuid>) -> Json<serde_json::Value> {
    Json(json!({
        "id": id,
        "label": "mock-source",
        "description": "Source from tams-mock",
        "created": "2008-05-27T18:51:00Z"
    }))
}

async fn flows() -> Json<serde_json::Value> {
    Json(json!([
        {
            "id": "eca3c5ff-d5b0-44b7-bd17-e58863f69bed",
            "source_id": "2aa143ac-0ab7-4d75-bc32-5c00c13d186f",
            "label": "bbb video",
            "format": "urn:x-nmos:format:video"
        }
    ]))
}

async fn flow(Path(id): Path<Uuid>) -> Json<serde_json::Value> {
    Json(json!({
        "id": id,
        "source_id": "2aa143ac-0ab7-4d75-bc32-5c00c13d186f",
        "label": "mock-flow",
        "format": "urn:x-nmos:format:video"
    }))
}

async fn segments(Path(flow_id): Path<Uuid>) -> Json<serde_json::Value> {
    let _ = flow_id;
    Json(json!([
        {
            "timerange": "[0:0_5:0)",
            "object_id": "obj-1",
            "get_urls": [
                { "url": "http://127.0.0.1:4010/media/obj-1" }
            ]
        },
        {
            "timerange": "[5:0_10:0)",
            "object_id": "obj-2",
            "get_urls": [
                { "url": "http://127.0.0.1:4010/media/obj-2" }
            ]
        }
    ]))
}
