use std::net::{TcpListener, TcpStream};

use common::*;
use tfhe::prelude::*;
use tfhe::safe_serialization::{safe_deserialize, safe_serialize};
use tfhe::{set_server_key, FheBool, FheUint16, ServerKey};
use std::error::Error;
use std::time::Instant;

type Res<T> = Result<T, Box<dyn Error>>;
mod bf;
use bf::{bf_encrypted, BfResult};

fn main() -> Res<()> {
    let listener = TcpListener::bind(ADDR).unwrap();
    println!("Currently listening on {ADDR}");
    let (mut stream, _) = listener.accept().unwrap();


    
    let sk = recv_server_key(&mut stream)?;
    set_server_key(sk.clone());
    rayon::broadcast(|_| set_server_key(sk.clone()));

    let(n, k) = recv_setup(&mut stream)?;
    println!("n = {n}, k = {k}");

    let w = recv_graph(&mut stream, n)?;
    let (d0, e_t) = recv_query(&mut stream, n)?;

    let t = Instant::now();
    let result = bf_encrypted(&w, &d0, &e_t, k);
    println!("bf_encrypted: {:.2?}", t.elapsed());

    send_response(&mut stream, &result)?;
    println!("done");
    Ok(())
}

fn recv_server_key(stream: &mut TcpStream) -> Res<ServerKey> {
    let bytes = recv_bytes(stream)?;
    Ok(safe_deserialize(bytes.as_slice(), KEY_LIMIT)?)
}

fn recv_setup(stream: &mut TcpStream) -> Res<(usize, usize)> {
    let n = u64::from_le_bytes(recv_bytes(stream)?.as_slice().try_into()?);
    let k = u64::from_le_bytes(recv_bytes(stream)?.as_slice().try_into()?);
    Ok((n as usize, k as usize))
}

fn recv_graph(stream: &mut TcpStream, n: usize) -> Res<Vec<Vec<FheUint16>>> {
    let mut w = Vec::new();
    for _ in 0..n {
        let mut row = Vec::new();
        for _ in 0..n {
            let bytes = recv_bytes(stream)?;
            let cell: FheUint16 = safe_deserialize(bytes.as_slice(), CT_LIMIT)?;
            row.push(cell);
        }
        w.push(row);
    }
    Ok(w)
}

fn recv_query(stream: &mut TcpStream, n: usize) -> Res<(Vec<FheUint16>, Vec<FheBool>)> {
    let mut d0 = Vec::new();
    for _ in 0..n {
        let bytes = recv_bytes(stream)?;
        let x: FheUint16 = safe_deserialize(bytes.as_slice(), CT_LIMIT)?;
        d0.push(x);
    }

    let mut e_t = Vec::new();
    for _ in 0..n {
        let bytes = recv_bytes(stream)?;
        let x: FheBool = safe_deserialize(bytes.as_slice(), CT_LIMIT)?;
        e_t.push(x);
    }
    Ok((d0, e_t))
}

fn send_response(stream: &mut TcpStream, r: &BfResult) -> Res<()> {

    let mut buf = Vec::new();
    safe_serialize(&r.cost, &mut buf, CT_LIMIT)?;
    send_bytes(stream, &buf)?;

    for node in &r.route {
        let mut buf = Vec::new();
        safe_serialize(node, &mut buf, CT_LIMIT)?;
        send_bytes(stream, &buf)?;
    }

    let mut buf = Vec::new();
    safe_serialize(&r.no_route, &mut buf, CT_LIMIT)?;
    send_bytes(stream, &buf)?;
    Ok(())
}