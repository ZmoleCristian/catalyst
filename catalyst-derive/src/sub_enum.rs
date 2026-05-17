use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{parenthesized, DeriveInput, Ident, Token};

use crate::{require_enum, require_unit_variants};

struct SubAttr {
    name: Ident,
    include: Vec<Ident>,
}

impl Parse for SubAttr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        input.parse::<Token![,]>()?;
        let include_kw: Ident = input.parse()?;
        if include_kw != "include" {
            return Err(syn::Error::new(include_kw.span(), "expected `include(...)` after the sub-enum name"));
        }
        let content;
        parenthesized!(content in input);
        let list: Punctuated<Ident, Token![,]> = Punctuated::parse_terminated(&content)?;
        Ok(SubAttr {
            name,
            include: list.into_iter().collect(),
        })
    }
}

pub fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    let parent = input.ident.clone();
    let data = require_enum(&input.data, &parent)?;
    let variants: Vec<_> = data.variants.iter().cloned().collect();
    require_unit_variants(&variants)?;

    let parent_variant_idents: Vec<_> = variants.iter().map(|v| v.ident.clone()).collect();

    let mut sub_attrs: Vec<SubAttr> = Vec::new();
    for a in &input.attrs {
        if a.path().is_ident("sub") {
            sub_attrs.push(a.parse_args::<SubAttr>()?);
        }
    }
    if sub_attrs.is_empty() {
        return Err(syn::Error::new(parent.span(), "SubEnum requires at least one #[sub(Name, include(...))]"));
    }

    let mut out = TokenStream::new();
    for s in &sub_attrs {
        for v in &s.include {
            if !parent_variant_idents.iter().any(|p| p == v) {
                return Err(syn::Error::new(v.span(), format!("variant `{}` not declared on parent enum `{}`", v, parent)));
            }
        }

        let sub_name = format_ident!("{}{}", parent, s.name);
        let inc = &s.include;
        let count = inc.len();

        let try_from_arms = inc.iter().map(|v| {
            quote! { #parent::#v => ::core::result::Result::Ok(Self::#v), }
        });
        let from_arms = inc.iter().map(|v| {
            quote! { #sub_name::#v => Self::#v, }
        });
        let label_arms = inc.iter().map(|v| {
            quote! { Self::#v => <#parent as ::catalyst::structs::vendored::derives::EnumLabel>::label(&#parent::#v), }
        });

        out.extend(quote! {
            #[derive(::core::clone::Clone, ::core::marker::Copy, ::core::fmt::Debug, ::core::cmp::PartialEq, ::core::cmp::Eq, ::core::hash::Hash, ::serde::Serialize, ::serde::Deserialize)]
            #[serde(rename_all = "snake_case")]
            pub enum #sub_name { #( #inc ),* }

            impl ::catalyst::structs::vendored::derives::EnumIter for #sub_name {
                const ALL: &'static [Self] = &[#( Self::#inc ),*];
                const COUNT: usize = #count;
            }

            impl ::catalyst::structs::vendored::derives::EnumLabel for #sub_name {
                fn label(&self) -> &'static str {
                    match self { #( #label_arms )* }
                }
            }

            impl ::core::convert::TryFrom<#parent> for #sub_name {
                type Error = ::catalyst::meltdown::MeltDown;
                fn try_from(value: #parent) -> ::core::result::Result<Self, Self::Error> {
                    match value {
                        #( #try_from_arms )*
                        other => ::core::result::Result::Err(::catalyst::meltdown::MeltDown::validation_failed_field(
                            ::core::stringify!(#sub_name),
                            ::std::format!("{:?} is not a valid variant", other),
                        )),
                    }
                }
            }

            impl ::core::convert::From<#sub_name> for #parent {
                fn from(value: #sub_name) -> Self {
                    match value { #( #from_arms )* }
                }
            }

            impl ::catalyst::structs::vendored::derives::SubEnum<#parent> for #sub_name {}
        });
    }

    Ok(out)
}
