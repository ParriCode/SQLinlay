#![doc = include_str!("../README.md")]

#[cfg(not(feature = "sqlite"))]
compile_error!("sqlinlay only supports a SQLlite dialect (for now): enable the `sqlite` feature");

use proc_macro::TokenStream;
use quote::quote;
use syn::{LitStr, parse_macro_input};

#[proc_macro]
pub fn include_sql(input: TokenStream) -> TokenStream {
    let path = parse_macro_input!(input as LitStr);
    //Compile error that points to the path written by the user
    let error = |msg: String| -> TokenStream {
        syn::Error::new(path.span(), msg).to_compile_error().into()
    };

    //The path starts at the Cargo.toml of the crate that uses the macro, also inside a workspace
    let Ok(root) = std::env::var("CARGO_MANIFEST_DIR") else {
        return error("CARGO_MANIFEST_DIR is not set, include_sql! needs cargo".to_string());
    };
    let full_path = std::path::Path::new(&root).join(path.value());

    // why u8 ?
    // All relevant SQL delimiter are ASCII characters
    // In UTF-8 it is imposible that ASCII bytes neve appear inside multibyte character, because of 0xXX format
    // So character can be safely match individual bytes whitout decoding Unicode characters
    let v_content: Vec<u8> = match std::fs::read(&full_path) {
        Ok(content) => content,
        Err(err) => {
            return error(format!(
                "Cannot read SQL file {}: {err}",
                full_path.display()
            ));
        }
    };

    let mut final_text_utf8 = Vec::with_capacity(v_content.len());
    let mut chars = v_content.into_iter().peekable();
    //If this variable is some, this mean that the loop is in a comment
    //So that implies that no fuking shit can be removed from original SQL file
    let mut quote_char: Option<u8> = None;
    let mut pending_space = false;
    while let Some(c) = chars.next() {
        match c {
            //comments
            b'"' | b'\'' | b'`' => {
                //This solve a bug where space before quotes is erased
                if pending_space && !final_text_utf8.is_empty() {
                    final_text_utf8.push(b' ');
                }
                pending_space = false;
                final_text_utf8.push(c);

                if let Some(quote) = quote_char {
                    if c == quote {
                        if chars.next_if_eq(&quote).is_some() {
                            //quotes inside the same quote Exmaple " Hey ""Paco""" " ,
                            //  this generate -> \Hey "Paco"\ value by SLQ
                            final_text_utf8.push(quote);
                        } else {
                            //Close quotes
                            quote_char = None
                        }
                    }
                } else {
                    //open quotes
                    quote_char = Some(c);
                }
            }
            //This mean that we are inside quote marks section, so all must be literal in the final outpur string
            _ if quote_char.is_some() => final_text_utf8.push(c),
            b'-' if chars.next_if_eq(&b'-').is_some() => {
                chars.find(|&ch| ch == b'\n');
                {
                    pending_space = true;
                }
            }
            b'/' if chars.next_if_eq(&b'*').is_some() => {
                while let Some(c) = chars.next() {
                    if c == b'*' && chars.next_if_eq(&b'/').is_some() {
                        break;
                    }
                }
                pending_space = true;
            }
            //open brackets works like quotes, but it closes with ], not with another [
            b'[' => {
                if pending_space && !final_text_utf8.is_empty() {
                    final_text_utf8.push(b' ');
                }
                pending_space = false;

                final_text_utf8.push(c);
                chars.by_ref().find(|&ch| {
                    final_text_utf8.push(ch);
                    ch == b']'
                });
            }
            //This is the part of variable with parenthesis, this ugly thing of sqlite must
            // preserve text into parenthesis in variables
            b'$' | b'@' | b':' | b'#' => {
                if pending_space && !final_text_utf8.is_empty() {
                    final_text_utf8.push(b' ');
                }
                pending_space = false;
                final_text_utf8.push(c);

                let mut has_name = false;

                while chars.peek().is_some_and(|b| {
                    b.is_ascii_alphanumeric() || *b >= 0x80 || matches!(b, b'_' | b'$')
                }) {
                    final_text_utf8.push(chars.next().unwrap());
                    has_name = true;
                }

                //Copy until ) , SQLite does not allow spaces inside
                if has_name && chars.peek() == Some(&b'(') {
                    chars.by_ref().find(|&ch| {
                        final_text_utf8.push(ch);
                        ch == b')'
                    });
                }
            }
            b' ' | b'\t' | b'\n' | b'\r' | b'\x0C' => pending_space = true,
            _ => {
                if pending_space && !final_text_utf8.is_empty() {
                    final_text_utf8.push(b' '); // put the pending space that was not put before
                    //On this way we can erase stupid spaces file SELECT      *     FROM cars; and
                    //  convert it to SELECT * FROM cars;
                }
                pending_space = false;
                final_text_utf8.push(c);
            }
        }
    }
    let Ok(output) = String::from_utf8(final_text_utf8) else {
        return error(format!(
            "SQL file {} is not valid UTF-8",
            full_path.display()
        ));
    };
    //Cargo only tracks files used by include_bytes!, so this forces a rebuild when the SQL changes
    let Some(full_path) = full_path.to_str() else {
        return error(format!(
            "The path {} is not valid UTF-8",
            full_path.display()
        ));
    };
    quote! {{
        const _: &[u8] = include_bytes!(#full_path);
        #output
    }}
    .into()
}
