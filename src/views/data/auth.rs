use crate::{
    meltdown::*,
    structs::{
        auth::{LoginInput, RegisterInput},
        vendored::auth::SessionContext,
    },
};
#[cfg(not(target_arch = "wasm32"))]
use crate::{
    Ctx,
    routines::auth::{login::run as login_run, logout::run as logout_run, register::run as register_run},
};
#[cfg(target_arch = "wasm32")]
use crate::views::vendored::api_client::{post_json, post_unit};

pub async fn do_login(input: LoginInput) -> Result<SessionContext, MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use leptos::prelude::expect_context;
        let ctx = expect_context::<Ctx>();
        let out = login_run(
            &ctx,
            LoginInput {
                email: input.email,
                password: input.password,
            },
        )
        .await?;
        Ok(out.session)
    }
    #[cfg(target_arch = "wasm32")]
    {
        post_json("/api/auth/login", &input).await
    }
}

pub async fn do_register(input: RegisterInput) -> Result<SessionContext, MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use leptos::prelude::expect_context;
        let ctx = expect_context::<Ctx>();
        let out = register_run(
            &ctx,
            RegisterInput {
                email: input.email,
                password: input.password,
                first_name: input.first_name,
                last_name: input.last_name,
            },
        )
        .await?;
        Ok(out.session)
    }
    #[cfg(target_arch = "wasm32")]
    {
        post_json("/api/auth/register", &input).await
    }
}

pub async fn do_logout() -> Result<(), MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use leptos::prelude::expect_context;
        let ctx = expect_context::<Ctx>();
        let session = ctx.require_session_pending_ok()?;
        logout_run(&ctx, session).await
    }
    #[cfg(target_arch = "wasm32")]
    {
        post_unit("/api/auth/logout").await
    }
}
