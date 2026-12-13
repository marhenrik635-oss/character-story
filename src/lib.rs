//! cs-rs sebagai library: engine inti yang dipakai binary lokal
//! (`src/main.rs`) dan Cloudflare Worker (`src/cf.rs`, wasm32 saja).
//!
//! `humanize`, `prompt`, dan `providers` sengaja murni olah string dan JSON,
//! jadi bisa terbuild untuk `wasm32-unknown-unknown` tanpa filesystem,
//! socket blocking, atau thread. Lapisan platformnya terpisah:
//! native pakai tiny_http + ureq + library.jsonl, Worker pakai fetch + D1.

pub mod humanize;
pub mod prompt;
pub mod providers;
pub mod ui;

#[cfg(target_arch = "wasm32")]
pub mod cf;
