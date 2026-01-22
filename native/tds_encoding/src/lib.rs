//! String encoding/decoding NIF for Elixir using Rust's encoding crate.
//!
//! Provides fast character encoding conversion for encodings like
//! Windows-1252, Shift_JIS, GBK, Big5, EUC-KR, etc.
//!
//! All WHATWG encoding labels are supported.

use encoding::label::encoding_from_whatwg_label;
use encoding::{DecoderTrap, EncoderTrap};
use rustler::{Binary, Env, Error, NifResult, OwnedBinary};
use std::io::Write;

/// Decodes a binary from the specified encoding to a UTF-8 string.
///
/// # Arguments
/// * `in_binary` - The binary data to decode
/// * `enc` - The source encoding label (WHATWG format, e.g., "windows-1252")
///
/// # Returns
/// * The decoded UTF-8 string, or BadArg error if encoding is unknown
#[rustler::nif]
fn decode(in_binary: Binary, enc: String) -> NifResult<String> {
    match encoding_from_whatwg_label(&enc) {
        Some(encoding) => {
            let in_slice = in_binary.as_slice();
            encoding
                .decode(in_slice, DecoderTrap::Replace)
                .map_err(|_| Error::BadArg)
        }
        None => Err(Error::BadArg),
    }
}

/// Encodes a UTF-8 string to the specified encoding.
///
/// # Arguments
/// * `env` - The Erlang environment
/// * `in_str` - The UTF-8 string to encode
/// * `enc` - The target encoding label (WHATWG format, e.g., "shift_jis")
///
/// # Returns
/// * The encoded binary data, or BadArg error if encoding is unknown
#[rustler::nif]
fn encode<'a>(env: Env<'a>, in_str: &str, enc: String) -> NifResult<Binary<'a>> {
    match encoding_from_whatwg_label(&enc) {
        Some(encoding) => {
            let enc_bytes = encoding
                .encode(in_str, EncoderTrap::Replace)
                .map_err(|_| Error::BadArg)?;

            let mut bin = OwnedBinary::new(enc_bytes.len()).ok_or(Error::BadArg)?;
            bin.as_mut_slice()
                .write_all(&enc_bytes)
                .map_err(|_| Error::BadArg)?;

            Ok(bin.release(env))
        }
        None => Err(Error::BadArg),
    }
}

rustler::init!("Elixir.Tds.Encoding");
