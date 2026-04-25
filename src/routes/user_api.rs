use axum::{extract::Path, routing::get, Json, Router};
use serde_json::{json, Value};

use crate::{cata_log, meltdown::MeltDown, structs::Users};

async fn get_user_handler(Path(user_id): Path<i32>) -> Result<Json<Value>, MeltDown> {
    cata_log!(Info, format!("Fetching user with ID: {}", user_id));

    match Users::get_user_by_id(user_id).await {
        Ok(user) => {
            cata_log!(Info, format!("Successfully fetched user: {}", user.username));
            Ok(Json(json!({
                "status": "success",
                "data": {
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
            })))
        }
        Err(e) => {
            cata_log!(Warning, format!("Failed to fetch user {}: {}", user_id, e.log_message()));
            Err(e)
        }
    }
}

async fn list_users_handler() -> Result<Json<Value>, MeltDown> {
    cata_log!(Info, "Listing all users");

    match Users::get_all_users().await {
        Ok(users) => {
            let user_list: Vec<_> = users
                .iter()
                .map(|user| {
                    json!({
                        "id": user.id,
                        "username": user.username,
                        "email": user.email,
                        "first_name": user.first_name,
                        "last_name": user.last_name,
                        "role": user.role,
                        "active": user.active,
                        "created_at": user.created_at,
                        "updated_at": user.updated_at
                    })
                })
                .collect();

            cata_log!(Info, format!("Found {} active users", users.len()));
            Ok(Json(json!({
                "status": "success",
                "data": {
                    "users": user_list,
                    "count": users.len()
                }
            })))
        }
        Err(e) => {
            cata_log!(Warning, format!("Failed to count users: {}", e.log_message()));
            Err(e)
        }
    }
}

pub fn routes() -> Router {
    Router::new().route("/users", get(list_users_handler)).route("/users/:id", get(get_user_handler))
}
