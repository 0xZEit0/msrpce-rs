use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

#[proc_macro_derive(NdrSerialize)]
pub fn ndr_serialize_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let serialize_body = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => {
                let field_serializers = fields.named.iter().map(|f| {
                    let field_name = &f.ident;
                    quote! { ndr_rs::NdrSerialize::serialize(&self.#field_name, cursor)?; }
                });
                quote! {
                    fn serialize(&self, cursor: &mut ndr_rs::core::NdrCursor) -> Result<(), String> {
                        #(#field_serializers)*
                        Ok(())
                    }
                }
            }
            Fields::Unnamed(fields) => {
                let field_serializers = (0..fields.unnamed.len()).map(|i| {
                    let index = syn::Index::from(i);
                    quote! { ndr_rs::NdrSerialize::serialize(&self.#index, cursor)?; }
                });
                quote! {
                    fn serialize(&self, cursor: &mut ndr_rs::core::NdrCursor) -> Result<(), String> {
                        #(#field_serializers)*
                        Ok(())
                    }
                }
            }
            Fields::Unit => {
                quote! {
                    fn serialize(&self, _cursor: &mut ndr_rs::core::NdrCursor) -> Result<(), String> {
                        Ok(())
                    }
                }
            }
        },
        Data::Enum(_data) => {
            quote! {
                compile_error!("NdrSerialize derive does not support enums yet; implement NdrUnion or NdrSerialize manually.");
            }
        }
        Data::Union(_data) => {
            quote! {
                compile_error!("NdrSerialize derive does not support Rust unions; implement NdrSerialize manually.");
            }
        }
    };

    let expanded = quote! {
        impl #impl_generics ndr_rs::NdrSerialize for #name #ty_generics #where_clause {
            #serialize_body
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_derive(NdrDeserialize)]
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
                    quote! { #field_name: <#field_type as ndr_rs::NdrDeserialize>::deserialize(cursor)?, }
                });
                quote! {
                    fn deserialize(cursor: &mut ndr_rs::core::NdrCursor) -> Result<Self, String> {
                        Ok(Self {
                            #(#field_deserializers)*
                        })
                    }
                }
            }
            Fields::Unnamed(fields) => {
                let field_deserializers = (0..fields.unnamed.len()).map(|i| {
                    let field_type = &fields.unnamed[i].ty;
                    quote! { <#field_type as ndr_rs::NdrDeserialize>::deserialize(cursor)?, }
                });
                quote! {
                    fn deserialize(cursor: &mut ndr_rs::core::NdrCursor) -> Result<Self, String> {
                        Ok(Self(
                            #(#field_deserializers)*
                        ))
                    }
                }
            }
            Fields::Unit => {
                quote! {
                    fn deserialize(_cursor: &mut ndr_rs::core::NdrCursor) -> Result<Self, String> {
                        Ok(Self)
                    }
                }
            }
        },
        Data::Enum(_data) => {
            quote! {
                compile_error!("NdrDeserialize derive does not support enums yet; implement NdrUnion or NdrDeserialize manually.");
            }
        }
        Data::Union(_data) => {
            quote! {
                compile_error!("NdrDeserialize derive does not support Rust unions; implement NdrDeserialize manually.");
            }
        }
    };

    let expanded = quote! {
        impl #impl_generics ndr_rs::NdrDeserialize for #name #ty_generics #where_clause {
            #deserialize_body
        }
    };

    TokenStream::from(expanded)
}
