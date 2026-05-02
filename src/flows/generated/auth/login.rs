pub use crate::structs::generated::auth::{LoginInput, LoginOutput};
use crate::{crank::Crank, meltdown::*, routines, Ctx};

pub async fn run(ctx: &Ctx, input: LoginInput) -> Result<LoginOutput, MeltDown> {
    Crank::none()
        .run(|| {
            routines::generated::auth::login::run(
                ctx,
                LoginInput {
                    email: input.email.clone(),
                    password: input.password.clone(),
                },
            )
        })
        .await
}
