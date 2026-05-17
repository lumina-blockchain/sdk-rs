extern crate proc_macro;
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemMod, ItemFn};

#[proc_macro_attribute]
pub fn lumina_contract(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemMod);
    let expanded = quote! { #input };
    TokenStream::from(expanded)
}

#[proc_macro_attribute]
pub fn init(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let expanded = quote! {
        #[no_mangle]
        #input
    };
    TokenStream::from(expanded)
}

#[proc_macro_attribute]
pub fn view(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let name = &input.sig.ident;
    let inputs = &input.sig.inputs;
    let output = &input.sig.output;
    let block = &input.block;
    
    let view_marker = syn::Ident::new(&format!("__view_{}", name), name.span());
    
    // Generate decoding logic for inputs
    let mut decode_logic = quote! {};
    let mut arg_names = Vec::new();
    let mut offset: usize = 0;

    for (i, arg) in inputs.iter().enumerate() {
        if let syn::FnArg::Typed(pat_type) = arg {
            let ty = &pat_type.ty;
            let arg_name = syn::Ident::new(&format!("arg_{}", i), name.span());
            decode_logic.extend(quote! {
                let #arg_name: #ty = unsafe { 
                    core::ptr::read(arg_buf.as_ptr().add(#offset) as *const #ty) 
                };
            });
            arg_names.push(arg_name);
            // We use 32-byte slots for safety/alignment
            offset += 32;
        }
    }

    let expanded = quote! {
        #[no_mangle]
        pub extern "C" fn #name() {
            fn __internal_view(#inputs) #output #block
            
            let mut arg_buf = [0u8; 512];
            lumina_std::get_input(arg_buf.as_mut_ptr());
            
            #decode_logic
            
            let res = __internal_view(#(#arg_names),*);
            lumina_std::set_output(res.to_string());
        }

        #[no_mangle]
        pub extern "C" fn #view_marker() {}
    };
    
    TokenStream::from(expanded)
}

#[proc_macro_attribute]
pub fn endpoint(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let name = &input.sig.ident;
    let inputs = &input.sig.inputs;
    let output = &input.sig.output;
    let block = &input.block;
    
    let endpoint_marker = syn::Ident::new(&format!("__endpoint_{}", name), name.span());
    
    // Generate decoding logic for inputs
    let mut decode_logic = quote! {};
    let mut arg_names = Vec::new();
    let mut offset: usize = 0;

    for (i, arg) in inputs.iter().enumerate() {
        if let syn::FnArg::Typed(pat_type) = arg {
            let ty = &pat_type.ty;
            let arg_name = syn::Ident::new(&format!("arg_{}", i), name.span());
            decode_logic.extend(quote! {
                let #arg_name: #ty = unsafe { 
                    core::ptr::read(arg_buf.as_ptr().add(#offset) as *const #ty) 
                };
            });
            arg_names.push(arg_name);
            // We use 32-byte slots for safety/alignment
            offset += 32;
        }
    }

    let expanded = quote! {
        #[no_mangle]
        pub extern "C" fn #name() {
            fn __internal_endpoint(#inputs) #output #block
            
            let mut arg_buf = [0u8; 512];
            lumina_std::get_input(arg_buf.as_mut_ptr());
            
            #decode_logic
            
            __internal_endpoint(#(#arg_names),*);
        }

        #[no_mangle]
        pub extern "C" fn #endpoint_marker() {}
    };
    TokenStream::from(expanded)
}
