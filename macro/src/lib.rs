#![recursion_limit = "1024"]

use proc_macro::TokenStream;

mod slots {
    include!(concat!(env!("OUT_DIR"), "/slots.rs"));
}

#[proc_macro_attribute]
pub fn tls_bomb(_attr: TokenStream, item: TokenStream) -> TokenStream {
    std::hint::black_box(slots::touch_all());
    item
}

#[proc_macro_derive(TlsBomb)]
pub fn derive_tls_bomb(_input: TokenStream) -> TokenStream {
    std::hint::black_box(slots::touch_all());
    TokenStream::new()
}
