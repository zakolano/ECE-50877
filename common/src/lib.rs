use std::io::{Read, Result, Write};
pub mod graph;
pub mod bf;

pub const ADDR: &str = "127.0.0.1:5877";
pub const KEY_LIMIT: u64 = 1 << 30;
pub const CT_LIMIT: u64 = 1 << 20;

pub fn send_bytes(w: &mut impl Write, bytes: &[u8]) -> Result <()>{
    w.write_all(&(bytes.len() as u64).to_le_bytes())?;
    w.write_all(bytes)
}

pub fn recv_bytes(r: &mut impl Read) -> Result <Vec<u8>>{
    let mut len = [0u8; 8];
    r.read_exact(&mut len)?;
    let mut buf = vec![0u8; u64::from_le_bytes(len) as usize];
    r.read_exact(&mut buf)?;
    Ok(buf)
}