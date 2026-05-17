use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

use crate::{extract_label, require_enum, require_unit_variants};

pub fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let name = input.ident.clone();
    let data = require_enum(&input.data, &name)?;
    let variants: Vec<_> = data.variants.iter().cloned().collect();
    require_unit_variants(&variants)?;

    let mut arms = Vec::with_capacity(variants.len());
    for v in &variants {
        let vname = &v.ident;
        let label = extract_label(&v.attrs)?
            .ok_or_else(|| syn::Error::new(vname.span(), format!("variant `{vname}` is missing #[label(\"...\")]; every EnumLabel variant must have one")))?;
        arms.push(quote! { Self::#vname => #label, });
    }

    Ok(quote! {
        impl ::catalyst::structs::vendored::derives::EnumLabel for #name {
            fn label(&self) -> &'static str {
                match self { #(#arms)* }
            }
        }
    })
}
