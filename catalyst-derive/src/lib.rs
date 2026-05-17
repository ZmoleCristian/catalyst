use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Attribute, Data, DataEnum, DataStruct, DeriveInput, Field, Fields, Ident, LitStr, Meta, Variant};

mod enum_label;
mod enum_iter;
mod sub_enum;
mod sort_fields;

#[proc_macro_derive(EnumLabel, attributes(label))]
pub fn derive_enum_label(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    enum_label::expand(input).unwrap_or_else(|e| e.to_compile_error()).into()
}

#[proc_macro_derive(EnumIter)]
pub fn derive_enum_iter(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    enum_iter::expand(input).unwrap_or_else(|e| e.to_compile_error()).into()
}

#[proc_macro_derive(SubEnum, attributes(sub))]
pub fn derive_sub_enum(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    sub_enum::expand(input).unwrap_or_else(|e| e.to_compile_error()).into()
}

#[proc_macro_derive(SortFields, attributes(sort_exclude, sort_as, label))]
pub fn derive_sort_fields(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    sort_fields::expand(input).unwrap_or_else(|e| e.to_compile_error()).into()
}

pub(crate) fn require_enum(data: &Data, name: &Ident) -> syn::Result<DataEnum> {
    match data {
        Data::Enum(e) => Ok(e.clone()),
        _ => Err(syn::Error::new(name.span(), "this derive only applies to enums")),
    }
}

pub(crate) fn require_struct(data: &Data, name: &Ident) -> syn::Result<DataStruct> {
    match data {
        Data::Struct(s) => Ok(s.clone()),
        _ => Err(syn::Error::new(name.span(), "this derive only applies to structs")),
    }
}

pub(crate) fn require_unit_variants(variants: &[Variant]) -> syn::Result<()> {
    for v in variants {
        match v.fields {
            Fields::Unit => {}
            _ => return Err(syn::Error::new(v.ident.span(), "only unit variants are supported")),
        }
    }
    Ok(())
}

pub(crate) fn extract_label(attrs: &[Attribute]) -> syn::Result<Option<LitStr>> {
    for a in attrs {
        if a.path().is_ident("label") {
            let lit: LitStr = a.parse_args()?;
            return Ok(Some(lit));
        }
    }
    Ok(None)
}

pub(crate) fn has_attr(attrs: &[Attribute], name: &str) -> bool {
    attrs.iter().any(|a| a.path().is_ident(name))
}

pub(crate) fn extract_str_attr(attrs: &[Attribute], name: &str) -> syn::Result<Option<LitStr>> {
    for a in attrs {
        if a.path().is_ident(name) {
            let lit: LitStr = a.parse_args()?;
            return Ok(Some(lit));
        }
    }
    Ok(None)
}

pub(crate) fn named_fields(s: &DataStruct, name: &Ident) -> syn::Result<Vec<Field>> {
    match &s.fields {
        Fields::Named(named) => Ok(named.named.iter().cloned().collect()),
        _ => Err(syn::Error::new(name.span(), "SortFields requires a struct with named fields")),
    }
}

pub(crate) fn snake_to_pascal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut up = true;
    for c in s.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

pub(crate) fn snake_to_title(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut up = true;
    for c in s.chars() {
        if c == '_' {
            out.push(' ');
            up = true;
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

pub(crate) fn snake_to_screaming(s: &str) -> String {
    s.to_uppercase()
}

pub(crate) fn _unused_ts() -> TokenStream2 {
    quote! {}
}

pub(crate) fn _format_ident_camel(s: &str) -> Ident {
    format_ident!("{}", snake_to_pascal(s))
}
