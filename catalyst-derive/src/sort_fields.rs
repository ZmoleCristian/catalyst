use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::DeriveInput;

use crate::{extract_label, extract_str_attr, has_attr, named_fields, require_struct, snake_to_pascal, snake_to_screaming, snake_to_title};

pub fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let row = input.ident.clone();
    let data = require_struct(&input.data, &row)?;
    let fields = named_fields(&data, &row)?;

    let mut variants: Vec<(syn::Ident, String, String, String)> = Vec::new();
    let mut const_decls: Vec<TokenStream> = Vec::new();

    for f in &fields {
        if has_attr(&f.attrs, "sort_exclude") {
            continue;
        }
        let ident = f.ident.as_ref().expect("named field must have ident");
        let field_name = ident.to_string();
        let variant_ident = format_ident!("{}", snake_to_pascal(&field_name));
        let const_ident = format_ident!("{}", snake_to_screaming(&field_name));

        let sql = match extract_str_attr(&f.attrs, "sort_as")? {
            Some(lit) => lit.value(),
            None => field_name.clone(),
        };
        let label = match extract_label(&f.attrs)? {
            Some(lit) => lit.value(),
            None => snake_to_title(&field_name),
        };

        let field_enum_name = format_ident!("{}SortField", row);
        const_decls.push(quote! {
            pub const #const_ident: #field_enum_name = #field_enum_name::#variant_ident;
        });

        variants.push((variant_ident, sql, label, String::new()));
    }

    if variants.is_empty() {
        return Err(syn::Error::new(row.span(), "SortFields requires at least one non-#[sort_exclude] field"));
    }

    let field_enum = format_ident!("{}SortField", row);
    let v_idents: Vec<_> = variants.iter().map(|(i, _, _, _)| i.clone()).collect();
    let sql_arms = variants.iter().map(|(i, sql, _, _)| quote! { Self::#i => #sql, });
    let label_arms = variants.iter().map(|(i, _, lbl, _)| quote! { Self::#i => #lbl, });
    let count = variants.len();

    Ok(quote! {
        #[derive(::core::clone::Clone, ::core::marker::Copy, ::core::fmt::Debug, ::core::cmp::PartialEq, ::core::cmp::Eq, ::core::hash::Hash, ::serde::Serialize, ::serde::Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum #field_enum { #( #v_idents ),* }

        impl ::catalyst::structs::vendored::derives::EnumIter for #field_enum {
            const ALL: &'static [Self] = &[#( Self::#v_idents ),*];
            const COUNT: usize = #count;
        }

        impl ::catalyst::structs::vendored::derives::EnumLabel for #field_enum {
            fn label(&self) -> &'static str {
                match self { #( #label_arms )* }
            }
        }

        impl #field_enum {
            pub const fn sql_name(self) -> &'static str {
                match self { #( #sql_arms )* }
            }
        }

        impl ::catalyst::structs::vendored::derives::SortFields for #row {
            type Field = #field_enum;
        }

        impl #row {
            #( #const_decls )*
        }
    })
}
