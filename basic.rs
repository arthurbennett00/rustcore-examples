//! Minimal rustcore usage: make a buffer, fill it,
//! sum it. Mirrors what the Go side does through
//! the FFI, minus the pointer handling.

use rustcore::buffer::Buffer;
use rustcore::simd;

fn main() {
    let buf = Buffer::new(1024);
    let out = simd::sum(buf.as_bytes());
    assert_eq!(out, 0);

    let filled = Buffer::from_slice(&[7u8; 512]);
    assert_eq!(simd::sum(filled.as_bytes()), 7 * 512);
    println!("rustcore {} — simd sum ok", "0.2");
}
