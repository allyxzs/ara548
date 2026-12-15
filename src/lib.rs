//! ARA 548 — Segundo Cérebro: mapa local de notas ligadas por barbante.

pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod servidor;
pub mod web;

pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
pub const PORTA: u16 = 5480;
