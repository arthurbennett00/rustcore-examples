//! Real-world-ish shape: stream chunks through the
//! SIMD sum and report throughput. This is the
//! pattern the cloudpipe worker uses for the
//! checksum stage.

use rustcore::simd;
use std::time::Instant;

const CHUNK: usize = 64 * 1024;

fn main() {
    let total = 16 * 1024 * 1024;
    let chunk = vec![(0u8).wrapping_mul(17); CHUNK];

    let start = Instant::now();
    let mut acc: u64 = 0;
    let mut produced = 0usize;
    while produced < total {
        let n = CHUNK.min(total - produced);
        acc = acc.wrapping_add(simd::sum(&chunk[..n]));
        produced += n;
    }
    let secs = start.elapsed().as_secs_f64();
    let mbps = (total as f64 / 1e6) / secs;
    println!(
        "summed {} MiB in {:.3}s ({:.1} MB/s), acc={:#x}",
        total / 1024 / 1024,
        secs,
        mbps,
        acc
    );
}
