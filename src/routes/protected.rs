use axum::{
    extract::{Extension, Request},
    middleware::from_fn,
    routing::get,
    Json, Router,
};
use serde_json::{json, Value};

use crate::{
    middleware::{jwt_auth_middleware, admin_auth_middleware, AuthenticatedUser},
    structs::Users,
};

/// Protected user endpoint - requires any authenticated user
async fn user_dashboard(Extension(auth_user): Extension<AuthenticatedUser>) -> Json<Value> {
    Json(json!({
        "message": "Welcome to your dashboard!",
        "user": {
            "id": auth_user.id,
            "username": auth_user.username,
            "role": auth_user.role
        },
        "access_level": "user"
    }))
}

/// Protected admin endpoint - requires admin role
async fn admin_dashboard(Extension(auth_user): Extension<AuthenticatedUser>) -> Json<Value> {
    Json(json!({
        "message": "Welcome to the admin dashboard!",
        "user": {
            "id": auth_user.id,
            "username": auth_user.username,
            "role": auth_user.role
        },
        "access_level": "admin",
        "admin_features": ["user_management", "system_config", "analytics"]
    }))
}

/// User profile endpoint - shows current user info
async fn user_profile(Extension(auth_user): Extension<AuthenticatedUser>) -> Json<Value> {
    // Get full user details from database
    match Users::get_user_by_id(auth_user.id).await {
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

/// Admin user list endpoint
async fn admin_users_list(Extension(auth_user): Extension<AuthenticatedUser>) -> Json<Value> {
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
                "id": auth_user.id,
                "username": auth_user.username
            }
        })),
        Err(e) => Json(json!({
            "success": false,
            "message": format!("Failed to fetch users: {}", e)
        }))
    }
}

pub fn routes() -> Router {
    Router::new()
        // User-level protected routes (any authenticated user)
        .route("/dashboard", get(user_dashboard))
        .route("/profile", get(user_profile))
        .layer(from_fn(jwt_auth_middleware))
        // Admin-only protected routes  
        .route("/admin/dashboard", get(admin_dashboard))
        .route("/admin/users", get(admin_users_list))
        .layer(from_fn(admin_auth_middleware))
}