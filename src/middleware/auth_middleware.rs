use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use axum_extra::extract::CookieJar;

use crate::{
    cata_log,
    meltdown::*,
    middleware::jwt::{validate_token, TokenType},
    structs::Users,
};

/// JWT authentication middleware for protected routes
/// Validates access token from httpOnly cookie and sets user context
pub async fn jwt_auth_middleware(
    jar: CookieJar,
    mut request: Request,
    next: Next,
) -> Result<Response, MeltDown> {
    // Extract access token from httpOnly cookie
    let access_token = jar
        .get("access_token")
        .ok_or_else(|| {
            cata_log!(Debug, "Missing access token cookie");
            MeltDown::session_missing()
        })?
        .value();

    // Validate the token
    let claims = validate_token(access_token).map_err(|e| {
        cata_log!(Debug, format!("Token validation failed: {}", e));
        e
    })?;

    // Verify it's an access token
    if claims.token_type != TokenType::Access {
        cata_log!(Warning, "Non-access token used for authentication");
        return Err(MeltDown::session_invalid("Not an access token"));
    }

    // Get user ID from token
    let user_id: i32 = claims.sub.parse().map_err(|_| {
        cata_log!(Warning, "Invalid user ID format in JWT");
        MeltDown::session_invalid("Invalid user ID in token")
    })?;

    // Verify user exists and is active
    let user = Users::get_user_by_id(user_id).await.map_err(|e| {
        cata_log!(Warning, format!("User lookup failed for ID {}: {}", user_id, e));
        MeltDown::new(MeltType::Unauthorized, "User not found")
    })?;

    if !user.active {
        cata_log!(Warning, format!("Inactive user attempted access: {} (ID: {})", user.username, user.id));
        return Err(MeltDown::new(MeltType::Unauthorized, "Account is inactive"));
    }

    // Store user info in request extensions for downstream handlers
    request.extensions_mut().insert(AuthenticatedUser {
        id: user.id,
        username: user.username.clone(),
        role: user.role.clone(),
        claims: claims.clone(),
    });

    cata_log!(Debug, format!("Authenticated user: {} (ID: {})", user.username, user.id));

    Ok(next.run(request).await)
}

/// User information extracted from validated JWT token
/// Available in request extensions after successful authentication
#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub id: i32,
    pub username: String,
    pub role: String,
    pub claims: crate::middleware::jwt::Claims,
}

impl AuthenticatedUser {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
    
    pub fn is_user(&self) -> bool {
        self.role == "user"
    }
    
    pub fn has_role(&self, role: &str) -> bool {
        self.role == role
    }
}

/// Admin-only authentication middleware  
/// Validates JWT and ensures user has admin role
pub async fn admin_auth_middleware(
    jar: CookieJar,
    mut request: Request,
    next: Next,
) -> Result<Response, MeltDown> {
    // Extract access token from httpOnly cookie
    let access_token = jar
        .get("access_token")
        .ok_or_else(|| {
            cata_log!(Debug, "Missing access token cookie");
            MeltDown::session_missing()
        })?
        .value();

    // Validate the token
    let claims = validate_token(access_token).map_err(|e| {
        cata_log!(Debug, format!("Token validation failed: {}", e));
        e
    })?;

    // Verify it's an access token
    if claims.token_type != TokenType::Access {
        cata_log!(Warning, "Non-access token used for authentication");
        return Err(MeltDown::session_invalid("Not an access token"));
    }

    // Get user ID from token
    let user_id: i32 = claims.sub.parse().map_err(|_| {
        cata_log!(Warning, "Invalid user ID format in JWT");
        MeltDown::session_invalid("Invalid user ID in token")
    })?;

    // Verify user exists and is active
    let user = Users::get_user_by_id(user_id).await.map_err(|e| {
        cata_log!(Warning, format!("User lookup failed for ID {}: {}", user_id, e));
        MeltDown::new(MeltType::Unauthorized, "User not found")
    })?;

    if !user.active {
        cata_log!(Warning, format!("Inactive user attempted access: {} (ID: {})", user.username, user.id));
        return Err(MeltDown::new(MeltType::Unauthorized, "Account is inactive"));
    }

    // Check for admin role
    if user.role != "admin" {
        cata_log!(Warning, format!("Non-admin user attempted admin access: {} (ID: {})", user.username, user.id));
        return Err(MeltDown::new(MeltType::Forbidden, "Admin access required"));
    }

    // Store user info in request extensions for downstream handlers
    request.extensions_mut().insert(AuthenticatedUser {
        id: user.id,
        username: user.username.clone(),
        role: user.role.clone(),
        claims: claims.clone(),
    });

    cata_log!(Debug, format!("Authenticated admin user: {} (ID: {})", user.username, user.id));

    Ok(next.run(request).await)
}