pub use crate::structs::generated::auth::{RegisterInput, RegisterOutput};
use crate::{crank::Crank, meltdown::*, routines, Ctx};

pub async fn run(ctx: &Ctx, input: RegisterInput) -> Result<RegisterOutput, MeltDown> {
    Crank::none()
        .run(|| {
            routines::generated::auth::register::run(
                ctx,
                RegisterInput {
                    email: input.email.clone(),
                    password: input.password.clone(),
                    first_name: input.first_name.clone(),
                    last_name: input.last_name.clone(),
                    phone: input.phone.clone(),
                },
            )
        })
        .await
}
