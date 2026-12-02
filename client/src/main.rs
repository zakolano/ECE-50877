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


fn main() -> Res <()>{
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .map(|a| a.parse())
        .collect::<Result<_, _>>()?;
    
    let (n, e, seed, k) = (args[0], args[1], args[2] as u64, args[3]);
    let s = *args.get(4).unwrap_or(&0);
    let t = *args.get(5).unwrap_or(&(n - 1));
    let g = random_graph(n, e, 20, seed);

    let t0 = Instant::now();
    let (ck, sk) = generate_keys(ConfigBuilder::default().build());
    let keygen_ms = t0.elapsed().as_millis();

    let d0 = source_vec(n, s);
    let e_t = target_onehot(n, t);
    let t0 = Instant::now();

    let w_enc = encrypt_graph(&g, &ck);
    let (d0_enc, e_t_enc) = encrypt_query(&d0, &e_t, &ck);
    let encrypt_ms = t0.elapsed().as_millis();

    let mut stream = TcpStream::connect(ADDR)?;
    let t0 = Instant::now();

    send_server_key(&mut stream, &sk)?;
    send_setup(&mut stream, n, k)?;
    send_graph(&mut stream, &w_enc)?;
    send_query(&mut stream, &d0_enc, &e_t_enc)?;
    let upload_ms = t0.elapsed().as_millis();


    let t0 = Instant::now();
    let (cost_enc, route_enc, no_route_enc) = recv_response(&mut stream, k)?;
    let bf_ms = u64::from_le_bytes(recv_bytes(&mut stream)?.as_slice().try_into()?);
    let wait_ms = t0.elapsed().as_millis();

    let cost: u16 = cost_enc.decrypt(&ck);
    let route: Vec<u8> = route_enc.iter().map(|r| r.decrypt(&ck)).collect();
    let no_route: bool = no_route_enc.decrypt(&ck);

    let correct = (cost, route.clone(), no_route) == bf_normal(&g, &d0, &e_t, k);
    let route_str = if no_route {
        "none".to_string()
    } else {
        decode_route(&route).iter().map(|v| v.to_string()).collect::<Vec<_>>().join("-")
    };
    let line = format!(
        "{n},{e},{seed},{k},{s},{t},{cost},{route_str},{correct},{keygen_ms},{encrypt_ms},{upload_ms},{bf_ms},{wait_ms}"
    );
    println!("{line}");
    append_csv("results.csv", &line)?;
    Ok(())
}
fn append_csv(path: &str, line: &str) -> Res<()> {
    use std::io::Write;
    let new_file = !std::path::Path::new(path).exists();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    if new_file {
        writeln!(f, "n,edges,seed,k,s,t,cost,route,correct,keygen_ms,encrypt_ms,upload_ms,bf_ms,wait_ms")?;
    }
    writeln!(f, "{line}")?;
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