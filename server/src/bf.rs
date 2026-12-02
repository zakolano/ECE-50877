use tfhe::prelude::*;
use tfhe::{FheBool, FheUint16, FheUint8};
use common::graph::INF;

pub struct BfResult {
    pub cost: FheUint16,
    pub route: Vec<FheUint8>,
    pub no_route: FheBool,
}

pub fn bf_encrypted(w: &[Vec<FheUint16>], d0: &[FheUint16], e_t: &[FheBool], k: usize) -> BfResult {
    let n = w.len();
    let mut d = d0.to_vec();
    let mut preds: Vec<Vec<FheUint8>> = Vec::new();

    for _ in 0..k {
        let d_prev = d.clone();
        let mut pred: Vec<FheUint8> = (0..n).map(|v| FheUint8::encrypt_trivial(v as u8)).collect();
        for v in 0..n {
            for u in 0..n {
                let cand = (&d_prev[u] + &w[u][v]).min(INF);
                let better = cand.lt(&d[v]);
                d[v] = better.select(&cand, &d[v]);
                pred[v] = better.select(&FheUint8::encrypt_trivial(u as u8), &pred[v]);
            }
        }
        preds.push(pred);
    }

    let mut cost = FheUint16::encrypt_trivial(0u16);
    for v in 0..n{
        cost = &cost + e_t[v].select(&d[v], &FheUint16::encrypt_trivial(0u16));
    }

    let no_route = cost.eq(INF);


    let mut cur = FheUint8::encrypt_trivial(0u8);
    for v in 0..n{
        cur = &cur + e_t[v].select(&FheUint8::encrypt_trivial(v as u8), &FheUint8::encrypt_trivial(0u8));
    }

    let mut route = vec![cur.clone()];
    for i in (0..k).rev() {

        let mut next = FheUint8::encrypt_trivial(0u8);
        for v in 0..n{
            let selection = cur.eq(v as u8);
            next = &next + selection.select(&preds[i][v], &FheUint8::encrypt_trivial(0u8));
        }
        cur = next;
        route.push(cur.clone());
    }

    BfResult {cost, route, no_route}
}