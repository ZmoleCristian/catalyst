use crate::{
    structs::vendored::{enums::FileVisibility, file_rows::File},
    Ctx,
};

pub fn is_visible_to(file: &File, ctx: &Ctx) -> bool {
    match file.visibility {
        FileVisibility::Public => true,
        FileVisibility::Private => is_owner_or_admin(file, ctx),
    }
}

pub fn is_owner_or_admin(file: &File, ctx: &Ctx) -> bool {
    ctx.is_admin() || ctx.current_user_matches(file.owner_id)
}
