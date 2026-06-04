extern crate proc_macro;
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemMod, ItemFn};

#[proc_macro_attribute]
pub fn lumina_contract(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemMod);
    
    // --- ABI EXTRACTION LOGIC ---
    let mut abi_functions = Vec::new();

    if let Some((_, ref items)) = input.content {
        for item in items {
            if let syn::Item::Fn(ref item_fn) = item {
                let mut function_type = None;
                for attr in &item_fn.attrs {
                    if attr.path().is_ident("init") {
                        function_type = Some("init");
                    } else if attr.path().is_ident("endpoint") {
                        function_type = Some("endpoint");
                    } else if attr.path().is_ident("view") {
                        function_type = Some("view");
                    }
                }

                if let Some(f_type) = function_type {
                    let name = item_fn.sig.ident.to_string();
                    
                    // Extract doc comments
                    let mut docs = Vec::new();
                    for attr in &item_fn.attrs {
                        if attr.path().is_ident("doc") {
                            if let syn::Meta::NameValue(syn::MetaNameValue { value: syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(lit_str), .. }), .. }) = &attr.meta {
                                docs.push(lit_str.value().trim().to_string());
                            }
                        }
                    }
                    let description = docs.join(" ");

                    // Extract inputs (arguments)
                    let mut inputs = Vec::new();
                    for fn_arg in &item_fn.sig.inputs {
                        if let syn::FnArg::Typed(pat_type) = fn_arg {
                            let arg_name = if let syn::Pat::Ident(pat_ident) = &*pat_type.pat {
                                pat_ident.ident.to_string()
                            } else {
                                "arg".to_string()
                            };
                            
                            let ty = &pat_type.ty;
                            let type_str = quote! { #ty }.to_string().replace(" ", "");
                            
                            inputs.push(serde_json::json!({
                                "name": arg_name,
                                "type": type_str
                            }));
                        }
                    }

                    // Extract outputs (return type)
                    let mut outputs = Vec::new();
                    if let syn::ReturnType::Type(_, ty) = &item_fn.sig.output {
                        let type_str = quote! { #ty }.to_string().replace(" ", "");
                        if type_str != "()" {
                            outputs.push(serde_json::json!({
                                "type": type_str
                            }));
                        }
                    }

                    abi_functions.push(serde_json::json!({
                        "name": name,
                        "type": f_type,
                        "description": description,
                        "inputs": inputs,
                        "outputs": outputs
                    }));
                }
            }
        }
    }

    let abi_json = serde_json::json!({
        "contract": "Lumina Smart Contract",
        "version": "1.2.0",
        "language": "Rust",
        "wasm_target": "wasm32-unknown-unknown",
        "functions": abi_functions
    });

    if let Ok(abi_str) = serde_json::to_string_pretty(&abi_json) {
        let _ = std::fs::write("abi.json", abi_str);
    }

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
