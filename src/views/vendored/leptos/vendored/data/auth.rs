use crate::meltdown::*;
use crate::structs::vendored::auth::SessionContext;
use crate::structs::vendored::leptos::{LoginInput, RegisterInput};

pub async fn do_login(input: LoginInput) -> Result<SessionContext, MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use leptos::prelude::expect_context;
        let ctx = expect_context::<crate::Ctx>();
        let out = crate::routines::generated::auth::login::run(
            &ctx,
            crate::structs::generated::auth::LoginInput {
                email: input.email,
                password: input.password,
            },
        )
        .await?;
        Ok(out.session)
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::views::vendored::leptos::vendored::api_client::post_json("/api/auth/login", &input).await
    }
}

pub async fn do_register(input: RegisterInput) -> Result<SessionContext, MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use leptos::prelude::expect_context;
        let ctx = expect_context::<crate::Ctx>();
        let out = crate::routines::generated::auth::register::run(
            &ctx,
            crate::structs::generated::auth::RegisterInput {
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
        crate::views::vendored::leptos::vendored::api_client::post_json("/api/auth/register", &input).await
    }
}

pub async fn do_logout() -> Result<(), MeltDown> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use leptos::prelude::expect_context;
        let ctx = expect_context::<crate::Ctx>();
        let session = ctx.require_session_pending_ok()?;
        crate::routines::generated::auth::logout::run(&ctx, session).await
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::views::vendored::leptos::vendored::api_client::post_unit("/api/auth/logout").await
    }
}

