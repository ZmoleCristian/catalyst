use axum::{extract::Extension, middleware::from_fn, routing::get, Json, Router};
use serde_json::{json, Value};

use crate::{
    middleware::auth_middleware::{admin_auth_middleware, session_auth_middleware, SessionContext},
    structs::Users,
};

async fn user_dashboard(Extension(ctx): Extension<SessionContext>) -> Json<Value> {
    let username = Users::get_user_by_id(ctx.user_id)
        .await
        .map(|u| u.username)
        .unwrap_or_default();

    Json(json!({
        "message": "Welcome to your dashboard!",
        "user": {
            "id": ctx.user_id,
            "username": username,
            "role": ctx.role,
        },
        "access_level": "user"
    }))
}

async fn admin_dashboard(Extension(ctx): Extension<SessionContext>) -> Json<Value> {
    let username = Users::get_user_by_id(ctx.user_id)
        .await
        .map(|u| u.username)
        .unwrap_or_default();

    Json(json!({
        "message": "Welcome to the admin dashboard!",
        "user": {
            "id": ctx.user_id,
            "username": username,
            "role": ctx.role,
        },
        "access_level": "admin",
        "admin_features": ["user_management", "system_config", "analytics"]
    }))
}

async fn user_profile(Extension(ctx): Extension<SessionContext>) -> Json<Value> {
    match Users::get_user_by_id(ctx.user_id).await {
        Ok(user) => Json(json!({
            "success": true,
            "user": {
                "id": user.id,
                "username": user.username,
                "email": user.email,
                "first_name": user.first_name,
                "last_name": user.last_name,
                "role": user.role,
                "active": user.active,
                "created_at": user.created_at,
                "updated_at": user.updated_at
            }
        })),
        Err(_) => Json(json!({
            "success": false,
            "message": "Failed to fetch user profile"
        }))
    }
}

async fn admin_users_list(Extension(ctx): Extension<SessionContext>) -> Json<Value> {
    let requester_username = Users::get_user_by_id(ctx.user_id)
        .await
        .map(|u| u.username)
        .unwrap_or_default();

    match Users::get_all_users().await {
        Ok(users) => Json(json!({
            "success": true,
            "total": users.len(),
            "users": users.iter().map(|u| json!({
                "id": u.id,
                "username": u.username,
                "email": u.email,
                "role": u.role,
                "active": u.active,
                "created_at": u.created_at
            })).collect::<Vec<_>>(),
            "requested_by": {
                "id": ctx.user_id,
                "username": requester_username,
            }
        })),
        Err(e) => Json(json!({
            "success": false,
            "message": format!("Failed to fetch users: {}", e)
        }))
    }
}

pub fn routes() -> Router {
    let user_routes = Router::new()
        .route("/dashboard", get(user_dashboard))
        .route("/profile", get(user_profile))
        .layer(from_fn(session_auth_middleware));

    let admin_routes = Router::new()
        .route("/admin/dashboard", get(admin_dashboard))
        .route("/admin/users", get(admin_users_list))
        .layer(from_fn(admin_auth_middleware));

    user_routes.merge(admin_routes)
}
