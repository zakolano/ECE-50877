use std::error::Error;
use std::net::TcpStream;
use std::time::Instant;
use common::*;
use tfhe::prelude::*;
use tfhe::safe_serialization::{safe_deserialize, safe_serialize};
use tfhe::{generate_keys, ConfigBuilder, FheBool, FheUint16, FheUint8, ServerKey};
use common::graph::*;
use encrypt::{encrypt_graph, encrypt_query};

use common::bf::{bf_normal, decode_route};

mod encrypt;
type Res<T> = Result<T, Box<dyn Error>>;


fn main() -> Result <(), Box<dyn std::error::Error>> {
    let (ck, sk) = generate_keys(ConfigBuilder::default().build());
    let g = random_graph(4, 5, 1, 0);
    let n = g.len();
    let (s, t, k) = (0, 3, 2);
    let mut stream = TcpStream::connect(ADDR)?;

    let d0 = source_vec(n, s);
    let e_t = target_onehot(n, t);
    let t0 = Instant::now();

    let w_enc = encrypt_graph(&g, &ck);
    let (d0_enc, e_t_enc) = encrypt_query(&d0, &e_t, &ck);
    println!("encrypt: {:.2?}", t0.elapsed());

    send_server_key(&mut stream, &sk)?;
    send_setup(&mut stream, n, k)?;
    send_graph(&mut stream, &w_enc)?;1
    send_query(&mut stream, &d0_enc, &e_t_enc)?;


    let t0 = Instant::now();
    let (cost_enc, route_enc, no_route_enc) = recv_response(&mut stream, k)?;
    println!("waited for server: {:.2?}", t0.elapsed());

        let cost: u16 = cost_enc.decrypt(&ck);
    let route: Vec<u8> = route_enc.iter().map(|r| r.decrypt(&ck)).collect();
    let no_route: bool = no_route_enc.decrypt(&ck);

    // 5. Print and check against the plaintext version on the same inputs.
    if no_route {
        println!("{s} -> {t}: no route within {k} hops");
    } else {
        println!("{s} -> {t}: cost {cost}, route {:?}", decode_route(&route));
    }
    let expected = bf_normal(&g, &d0, &e_t, k);
    if (cost, route, no_route) == expected {
        println!("matches bf_plain");
    } else {
        println!("MISMATCH, bf_plain gave {:?}", expected);
    }
    Ok(())
}

fn send_server_key(stream: &mut TcpStream, sk: &ServerKey) -> Res<()> {
    let mut buf = Vec::new();
    safe_serialize(sk, &mut buf, KEY_LIMIT)?;
    send_bytes(stream, &buf)?;
    Ok(())
}
fn send_setup(stream: &mut TcpStream, n: usize, k: usize) -> Res<()> {
    send_bytes(stream, &(n as u64).to_le_bytes())?;
    send_bytes(stream, &(k as u64).to_le_bytes())?;
    Ok(())
}

fn send_graph(stream: &mut TcpStream, w: &[Vec<FheUint16>]) -> Res<()> {
    for row in w {
        for cell in row {
            let mut buf = Vec::new();
            safe_serialize(cell, &mut buf, CT_LIMIT)?;
            send_bytes(stream, &buf)?;
        }
    }
    Ok(())
}

fn send_query(stream: &mut TcpStream, d0: &[FheUint16], e_t: &[FheBool]) -> Res<()> {
    for x in d0 {
        let mut buf = Vec::new();
        safe_serialize(x, &mut buf, CT_LIMIT)?;
        send_bytes(stream, &buf)?;
    }
    for b in e_t {
        let mut buf = Vec::new();
        safe_serialize(b, &mut buf, CT_LIMIT)?;
        send_bytes(stream, &buf)?;
    }
    Ok(())
}
fn recv_response(stream: &mut TcpStream, k: usize) -> Res<(FheUint16, Vec<FheUint8>, FheBool)> {
    let bytes = recv_bytes(stream)?;
    let cost: FheUint16 = safe_deserialize(bytes.as_slice(), CT_LIMIT)?;
    let mut route = Vec::new();
    for _ in 0..k + 1 {
        let bytes = recv_bytes(stream)?;
        let node: FheUint8 = safe_deserialize(bytes.as_slice(), CT_LIMIT)?;
        route.push(node);
    }
    let bytes = recv_bytes(stream)?;
    let no_route: FheBool = safe_deserialize(bytes.as_slice(), CT_LIMIT)?;
    Ok((cost, route, no_route))
}