use axum::{
    extract::Query,
    http::StatusCode,
    response::Html,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;

#[derive(Deserialize)]
struct Information {
    name: String,
    age: u32,
    best_friends: u32,
    best_friend: String,
    mom_name: String,
}

#[derive(Deserialize)]
struct VerifyRequest {
    name: String,
    mom_name: String,
}

async fn register(Json(p): Json<Information>) -> StatusCode {
    let file = OpenOptions::new().create(true).append(true).open("room.txt");
    let mut store = match file {
        Ok(f) => f,
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR,
    };
    let result = writeln!(
        store,
        "{},{},{},{},{}",
        p.name, p.age, p.mom_name, p.best_friend, p.best_friends
    );
    match result {
        Ok(_) => StatusCode::CREATED,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn search(Query(q): Query<HashMap<String, String>>) -> (StatusCode, String) {
    let wanted = q.get("name").cloned().unwrap_or_default();
    let content = fs::read_to_string("room.txt").unwrap_or_default();
    for line in content.lines() {
        if line.split(',').next() == Some(wanted.as_str()) {
            return (StatusCode::OK, line.to_string());
        }
    }
    (StatusCode::NOT_FOUND, "not found".to_string())
}

// Line format: name,age,mom_name,best_friend,best_friends
async fn verify(Json(v): Json<VerifyRequest>) -> (StatusCode, String) {
    let content = fs::read_to_string("room.txt").unwrap_or_default();
    for line in content.lines() {
        let mut parts = line.split(',');
        let name = parts.next();
        let _age = parts.next();
        let mom = parts.next();
        if name == Some(v.name.as_str()) && mom == Some(v.mom_name.as_str()) {
            return (StatusCode::OK, "verified".to_string());
        }
    }
    (StatusCode::UNAUTHORIZED, "no match".to_string())
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { Html(include_str!("../index.html")) }))
        .route("/api/register", post(register))
        .route("/api/search", get(search))
        .route("/api/verify", post(verify));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Open http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}
