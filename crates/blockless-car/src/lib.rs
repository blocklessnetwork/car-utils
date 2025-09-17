pub mod codec;
pub mod error;
pub mod header;
mod pb;
pub mod reader;
pub mod section;
pub mod unixfs;
mod unixfs_codec;
pub mod utils;
pub mod writer;

pub use codec::Decoder;
pub use header::CarHeader;
use multihash_codetable::{Blake2b256, Sha2_256};
use multihash_derive::MultihashDigest;

pub type Ipld = ipld::ipld::Ipld;

// Define a custom multihash code table, so that no external types leak into public interfaces.
#[derive(Copy, Clone, Debug, Eq, MultihashDigest, PartialEq)]
#[mh(alloc_size = 64)]
pub enum MultihashCode {
    /// SHA-256 (32-byte hash size)
    #[mh(code = 0x12, hasher = Sha2_256)]
    Sha2_256,
    /// BLAKE2b-256 (32-byte hash size)
    #[mh(code = 0xb220, hasher = Blake2b256)]
    Blake2b256,
}
