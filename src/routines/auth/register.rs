use crate::{
    bootstrap::cfg,
    cata_log,
    meltdown::*,
    models::{
        auth::{sessions, users as auth_users},
        users,
    },
    services::vendored::{crypto, time},
    structs::{
        auth::{RegisterInput, RegisterOutput},
        user::UserInsertable,
        vendored::auth::SessionContext,
        UserPublic,
    },
    Ctx,
};

pub async fn run(ctx: &Ctx, input: RegisterInput) -> Result<RegisterOutput, MeltDown> {
    let email = input.email.trim().to_lowercase();
    if email.is_empty() {
        return Err(MeltDown::validation_failed_field("email", "email is required"));
    }
    if input.password.len() < 8 {
        return Err(MeltDown::validation_failed_field("password", "password must be at least 8 characters"));
    }

    let mut conn = ctx.conn().await?;

    if auth_users::find_by_email(&mut conn, &email).await?.is_some() {
        return Err(MeltDown::validation_failed_field("email", "email already registered"));
    }

    let hash = crypto::hash_password(&input.password)?;
    let insertable = UserInsertable {
        email: email.clone(),
        password_hash: hash,
        first_name: input.first_name.trim().to_string(),
        last_name: input.last_name.trim().to_string(),
    };
    let user = users::create(&mut conn, &insertable).await?;

    let token = crypto::mint_session_token();
    let expires_at = time::now_unix() + cfg().auth.session_ttl_secs;
    let session_row = sessions::insert_session(&mut conn, user.id, &token, expires_at).await?;

    cata_log!(Info, format!("Registered user id={} email={}", user.id, user.email));
    let extras = crate::services::vendored::session_hooks::build_session_extras(&user);
    let session_ctx = SessionContext::new(session_row.id, user.id, user.role, &token).with_extras(extras);
    Ok(RegisterOutput {
        token,
        user: UserPublic::from(user),
        session: session_ctx,
    })
}
