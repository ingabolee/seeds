use rayon::prelude::*;
use mt19937::MT19937;
use rand_core::RngCore;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;


// -----------------------------
// Minimal u256 (no new crates)
// -----------------------------
#[derive(Clone, Copy)]
struct U256 {
    hi: u128,
    lo: u128,
}

impl U256 {
    #[inline(always)]
    fn zero() -> Self {
        Self { hi: 0, lo: 0 }
    }

    /// Parse decimal string into U256 (checked, panics on overflow > 256 bits)
    fn from_dec_str(s: &str) -> Self {
        let mut out = U256::zero();
        for c in s.bytes() {
            if !(b'0'..=b'9').contains(&c) {
                panic!("Invalid digit in key: {}", s);
            }
            let digit = (c - b'0') as u128;
            out = out.mul10();
            out = out.add_u128(digit);
        }
        out
    }

    #[inline(always)]
    fn mul10(self) -> Self {
        // self * 10 = self*8 + self*2
        let (lo2, carry2) = self.lo.overflowing_shl(1);
        let hi2 = (self.hi << 1) | (carry2 as u128);

        let (lo8, carry8) = self.lo.overflowing_shl(3);
        let hi8 = (self.hi << 3) | (carry8 as u128);

        let (lo, carry) = lo2.overflowing_add(lo8);
        let hi = hi2 + hi8 + (carry as u128);
        Self { hi, lo }
    }

    #[inline(always)]
    fn add_u128(self, x: u128) -> Self {
        let (lo, carry) = self.lo.overflowing_add(x);
        let hi = self.hi + (carry as u128);
        Self { hi, lo }
    }

    #[inline(always)]
    fn and_u128(self, mask: u128) -> u128 {
        self.lo & mask
    }
}

// -----------------------------
// Key logic
// -----------------------------
#[derive(Clone, Copy)]
struct KeyData {
    bits: u32,
    target: U256,
    mask: u128,
    msb: u128,
}

#[inline(always)]
fn bit_diff(a: u128, b: u128) -> u32 {
    (a ^ b).count_ones()
}

#[inline(always)]
fn advance_keys_fast(rng: &mut MT19937) {
    for _ in 0..195 {
        rng.next_u32();
    }
}

#[inline(always)]
fn gen_key(rng: &mut MT19937, kd: &KeyData) -> u128 {
    let v1 = rng.next_u32() as u128;
    let v2 = rng.next_u32() as u128;
    let v3 = rng.next_u32() as u128;
    let acc = (v1 << 64) | (v2 << 32) | v3;
    (acc & kd.mask) | kd.msb
}

fn load_keys_from_txt(path: &str) -> Vec<U256> {
    let file = File::open(path).expect("Failed to open TXT file");
    BufReader::new(file)
        .lines()
        .enumerate()
        .map(|(i, l)| {
            let s = l.expect("I/O error").trim().to_string();
            if s.is_empty() {
                panic!("Empty line at {}", i + 1);
            }
            U256::from_dec_str(&s)
        })
        .collect()
}

fn main() {
    let original_keys = load_keys_from_txt("keys.txt");
    let total_keys = original_keys.len();
    assert_eq!(total_keys, 82);

    let keys: Vec<KeyData> = (1..=total_keys)
        .map(|bits| {
            let bits_u = bits as u32;
            let mask = (1u128 << bits_u) - 1;
            KeyData {
                bits: bits_u,
                target: original_keys[bits - 1],
                mask,
                msb: 1u128 << (bits_u - 1),
            }
        })
        .collect();

    let max_seed: u64 = 100_000_000_000;
    let chunk_size: u64 = 1_000_000;
    let num_chunks = (max_seed + chunk_size - 1) / chunk_size;

    let mut generated = vec![0u128; total_keys];

    for (idx, kd) in keys.iter().enumerate() {
        let best_score = Arc::new(AtomicU64::new(u64::MAX));
        let best_seed = Arc::new(AtomicU64::new(u64::MAX));
        let threshold: u64 = 5;

        (0..num_chunks).into_par_iter().for_each(|chunk| {
            let start = chunk * chunk_size + 1;
            let end = (start + chunk_size - 1).min(max_seed);

            for seed in start..=end {
                let gseed = best_seed.load(Ordering::Relaxed);
                if seed >= gseed {
                    break;
                }

                let mut rng = MT19937::new_with_slice_seed(&[seed as u32]);
                advance_keys_fast(&mut rng);
                let k = gen_key(&mut rng, kd);
                let tgt = kd.target.and_u128(kd.mask);
                let score = bit_diff(tgt, k) as u64;

                let cur = best_score.load(Ordering::Relaxed);
                if score < cur || (score == cur && seed < gseed) {
                    if best_score
                        .compare_exchange(cur, score, Ordering::Relaxed, Ordering::Relaxed)
                        .is_ok()
                    {
                        best_seed.store(seed, Ordering::Relaxed);
                    }
                }

                if score < threshold {
                    break;
                }
            }
        });

        let seed = best_seed.load(Ordering::Relaxed);
        let mut rng = MT19937::new_with_slice_seed(&[seed as u32]);
        advance_keys_fast(&mut rng);
        generated[idx] = gen_key(&mut rng, kd);

        println!(
            "Key {:>2} DONE | best score {} | seed {}",
            idx + 1,
            best_score.load(Ordering::Relaxed),
            seed
        );
    }

    let mut out = File::create("generated.txt").expect("failed to create generated.txt");
    for k in generated {
        writeln!(out, "{}", k).unwrap();
    }

    println!("All keys processed. Results written to generated.txt");
}
