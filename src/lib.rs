extern crate proc_macro;

use proc_macro::TokenStream;

#[proc_macro_derive(VariantStruct)]
pub fn derive_variant_struct(item: TokenStream) -> TokenStream {
    todo!()
}
