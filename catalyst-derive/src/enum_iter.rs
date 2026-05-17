use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

use crate::{require_enum, require_unit_variants};

pub fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let name = input.ident.clone();
    let data = require_enum(&input.data, &name)?;
    let variants: Vec<_> = data.variants.iter().cloned().collect();
    require_unit_variants(&variants)?;

    let idents: Vec<_> = variants.iter().map(|v| v.ident.clone()).collect();
    let count = idents.len();

    Ok(quote! {
        impl ::catalyst::structs::vendored::derives::EnumIter for #name {
            const ALL: &'static [Self] = &[#( Self::#idents ),*];
            const COUNT: usize = #count;
        }
    })
}
