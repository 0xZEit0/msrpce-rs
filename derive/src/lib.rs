use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, parse_macro_input};

#[proc_macro_derive(NdrSerialize, attributes(ndr))]
pub fn ndr_serialize_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let serialize_body = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => {
                let field_serializers = fields.named.iter().map(|f| {
                    let field_name = &f.ident;
                    quote! { msrpce_ndr::NdrSerialize::serialize(&self.#field_name, cursor)?; }
                });
                quote! {
                    fn serialize(&self, cursor: &mut msrpce_ndr::core::NdrCursor) -> msrpce_ndr::NdrResult<()> {
                        #(#field_serializers)*
                        Ok(())
                    }
                }
            }
            Fields::Unnamed(fields) => {
                let field_serializers = (0..fields.unnamed.len()).map(|i| {
                    let index = syn::Index::from(i);
                    quote! { msrpce_ndr::NdrSerialize::serialize(&self.#index, cursor)?; }
                });
                quote! {
                    fn serialize(&self, cursor: &mut msrpce_ndr::core::NdrCursor) -> msrpce_ndr::NdrResult<()> {
                        #(#field_serializers)*
                        Ok(())
                    }
                }
            }
            Fields::Unit => {
                quote! {
                    fn serialize(&self, _cursor: &mut msrpce_ndr::core::NdrCursor) -> msrpce_ndr::NdrResult<()> {
                        Ok(())
                    }
                }
            }
        },
        Data::Enum(data) => {
            let tag_type =
                get_tag_type(&input.attrs).expect("Enums require #[ndr(tag_type = ...)]");

            let variant_serializers = data.variants.iter().map(|v| {
                let variant_name = &v.ident;
                let tag_value = get_tag_value(&v.attrs).expect("Enum variants require #[ndr(tag = ...)]");

                match &v.fields {
                    Fields::Named(fields) => {
                        let field_names: Vec<_> = fields.named.iter().map(|f| &f.ident).collect();
                        let field_tys: Vec<_> = fields.named.iter().map(|f| &f.ty).collect();
                        quote! {
                            #name::#variant_name { #(#field_names),* } => {
                                <#tag_type as msrpce_ndr::NdrSerialize>::serialize(&(#tag_value as #tag_type), cursor)?;
                                #(<#field_tys as msrpce_ndr::NdrSerialize>::serialize(#field_names, cursor)?;)*
                            }
                        }
                    }
                    Fields::Unnamed(fields) => {
                        let field_names: Vec<_> = (0..fields.unnamed.len())
                            .map(|i| format_ident!("f{}", i))
                            .collect();
                        let field_tys: Vec<_> = fields.unnamed.iter().map(|f| &f.ty).collect();
                        quote! {
                            #name::#variant_name(#(#field_names),*) => {
                                <#tag_type as msrpce_ndr::NdrSerialize>::serialize(&(#tag_value as #tag_type), cursor)?;
                                #(<#field_tys as msrpce_ndr::NdrSerialize>::serialize(#field_names, cursor)?;)*
                            }
                        }
                    }
                    Fields::Unit => {
                        quote! {
                            #name::#variant_name => {
                                <#tag_type as msrpce_ndr::NdrSerialize>::serialize(&(#tag_value as #tag_type), cursor)?;
                            }
                        }
                    }
                }
            });

            quote! {
                fn serialize(&self, cursor: &mut msrpce_ndr::core::NdrCursor) -> msrpce_ndr::NdrResult<()> {
                    match self {
                        #(#variant_serializers)*
                    }
                    Ok(())
                }
            }
        }
        Data::Union(_data) => {
            quote! {
                compile_error!("NdrSerialize derive does not support Rust unions; implement NdrSerialize manually.");
            }
        }
    };

    let expanded = quote! {
        impl #impl_generics msrpce_ndr::NdrSerialize for #name #ty_generics #where_clause {
            #serialize_body
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(NdrDeserialize, attributes(ndr))]
pub fn ndr_deserialize_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let deserialize_body = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => {
                let field_deserializers = fields.named.iter().map(|f| {
                    let field_name = &f.ident;
                    let field_type = &f.ty;
                    quote! { #field_name: <#field_type as msrpce_ndr::NdrDeserialize>::deserialize(cursor)?, }
                });
                quote! {
                    fn deserialize(cursor: &mut msrpce_ndr::core::NdrCursor) -> msrpce_ndr::NdrResult<Self> {
                        Ok(Self {
                            #(#field_deserializers)*
                        })
                    }
                }
            }
            Fields::Unnamed(fields) => {
                let field_deserializers = (0..fields.unnamed.len()).map(|i| {
                    let field_type = &fields.unnamed[i].ty;
                    quote! { <#field_type as msrpce_ndr::NdrDeserialize>::deserialize(cursor)?, }
                });
                quote! {
                    fn deserialize(cursor: &mut msrpce_ndr::core::NdrCursor) -> msrpce_ndr::NdrResult<Self> {
                        Ok(Self(
                            #(#field_deserializers)*
                        ))
                    }
                }
            }
            Fields::Unit => {
                quote! {
                    fn deserialize(_cursor: &mut msrpce_ndr::core::NdrCursor) -> msrpce_ndr::NdrResult<Self> {
                        Ok(Self)
                    }
                }
            }
        },
        Data::Enum(data) => {
            let tag_type =
                get_tag_type(&input.attrs).expect("Enums require #[ndr(tag_type = ...)]");

            let variant_deserializers = data.variants.iter().map(|v| {
                let variant_name = &v.ident;
                let tag_value = get_tag_value(&v.attrs).expect("Enum variants require #[ndr(tag = ...)]");

                match &v.fields {
                    Fields::Named(fields) => {
                        let field_deserializers = fields.named.iter().map(|f| {
                            let field_name = &f.ident;
                            let field_type = &f.ty;
                            quote! { #field_name: <#field_type as msrpce_ndr::NdrDeserialize>::deserialize(cursor)?, }
                        });
                        quote! {
                            t if t == (#tag_value as #tag_type) => {
                                Ok(#name::#variant_name {
                                    #(#field_deserializers)*
                                })
                            }
                        }
                    }
                    Fields::Unnamed(fields) => {
                        let field_deserializers = fields.unnamed.iter().map(|f| {
                            let field_type = &f.ty;
                            quote! { <#field_type as msrpce_ndr::NdrDeserialize>::deserialize(cursor)?, }
                        });
                        quote! {
                            t if t == (#tag_value as #tag_type) => {
                                Ok(#name::#variant_name(#(#field_deserializers)*))
                            }
                        }
                    }
                    Fields::Unit => {
                        quote! {
                            t if t == (#tag_value as #tag_type) => {
                                Ok(#name::#variant_name)
                            }
                        }
                    }
                }
            });

            quote! {
                fn deserialize(cursor: &mut msrpce_ndr::core::NdrCursor) -> msrpce_ndr::NdrResult<Self> {
                    let tag = <#tag_type as msrpce_ndr::NdrDeserialize>::deserialize(cursor)?;
                    match tag {
                        #(#variant_deserializers)*
                        _ => Err(format!("Unknown union tag: {:?}", tag).into()),
                    }
                }
            }
        }
        Data::Union(_data) => {
            quote! {
                compile_error!("NdrDeserialize derive does not support Rust unions; implement NdrDeserialize manually.");
            }
        }
    };

    let expanded = quote! {
        impl #impl_generics msrpce_ndr::NdrDeserialize for #name #ty_generics #where_clause {
            #deserialize_body
        }
    };

    TokenStream::from(expanded)
}

fn get_tag_type(attrs: &[syn::Attribute]) -> Option<syn::Type> {
    for attr in attrs {
        if attr.path().is_ident("ndr") {
            let mut tag_type = None;
            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("tag_type") {
                    tag_type = Some(meta.value()?.parse()?);
                }
                Ok(())
            });
            if tag_type.is_some() {
                return tag_type;
            }
        }
    }
    None
}

fn get_tag_value(attrs: &[syn::Attribute]) -> Option<syn::Expr> {
    for attr in attrs {
        if attr.path().is_ident("ndr") {
            let mut tag_value = None;
            let _ = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("tag") {
                    tag_value = Some(meta.value()?.parse()?);
                }
                Ok(())
            });
            if tag_value.is_some() {
                return tag_value;
            }
        }
    }
    None
}
