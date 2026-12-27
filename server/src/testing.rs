//! Test helpers: drive the real router with a signed-in user.

use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    access::PROPERTY_HEADER,
    app,
    auth::{AdminSetup, create_admin},
};

pub struct Client {
    pool: PgPool,
    token: String,
    property: String,
}

pub async fn send(
    pool: &PgPool,
    method: Method,
    uri: &str,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let body = match body {
        Some(body) => {
            request = request.header("content-type", "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };
    let response = app(pool.clone())
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn token(pool: &PgPool, username: &str, password: &str) -> String {
    let body = json!({ "username": username, "password": password });
    let (status, login) = send(pool, Method::POST, "/api/v1/auth/login", &[], Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{login}");
    login["token"].as_str().unwrap().to_string()
}

impl Client {
    /// Creates property `T1` with its first admin and signs in.
    pub async fn admin(pool: &PgPool) -> Self {
        let setup = AdminSetup {
            username: "admin".into(),
            full_name: "Admin".into(),
            property_code: "T1".into(),
            property_name: "Test".into(),
            timezone: "Asia/Jakarta".into(),
            currency: "IDR".into(),
        };
        create_admin(pool, setup, "rahasia-123".into())
            .await
            .unwrap();
        let (property,): (String,) = sqlx::query_as("SELECT id::text FROM properties")
            .fetch_one(pool)
            .await
            .unwrap();
        Self {
            pool: pool.clone(),
            token: token(pool, "admin", "rahasia-123").await,
            property,
        }
    }

    /// Another user on the same property.
    pub async fn login_as(&self, username: &str, password: &str) -> Self {
        Self {
            pool: self.pool.clone(),
            token: token(&self.pool, username, password).await,
            property: self.property.clone(),
        }
    }

    async fn call(&self, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let authorization = format!("Bearer {}", self.token);
        let headers = [
            ("authorization", authorization.as_str()),
            (PROPERTY_HEADER, self.property.as_str()),
        ];
        send(&self.pool, method, uri, &headers, body).await
    }

    pub async fn get(&self, uri: &str) -> (StatusCode, Value) {
        self.call(Method::GET, uri, None).await
    }

    pub async fn post(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        self.call(Method::POST, uri, Some(body)).await
    }

    pub async fn patch(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        self.call(Method::PATCH, uri, Some(body)).await
    }
}
