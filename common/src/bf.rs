use crate::graph::{Graph, INF};

fn select<T: Copy>(c: bool, a:T, b:T) -> T {if c { a } else { b }}

pub fn bf_normal(w: &Graph, d0: &[u16], e_t: &[bool], k:usize) -> (u16, Vec<u8>, bool) {
    let n = w.len();
    let mut d = d0.to_vec();
    let mut preds: Vec<Vec<u8>> = Vec::new();


    for _ in 0..k {
        let d_prev = d.clone();
        let mut pred: Vec<u8> = (0..n as u8).collect();
        for v in 0..n {
            for u in 0..n {
                let cand = d_prev[u].wrapping_add(w[u][v]).min(INF);
                let better = cand < d[v];
                d[v] = select(better, cand, d[v]);
                pred[v] = select(better, u as u8, pred[v]);
            }
        }
        preds.push(pred);
    }

    let mut cost = 0u16;
    for v in 0..n{
        cost += select(e_t[v], d[v], 0);
    }

    let no_route = cost == INF;

    let mut cur = 0u8;
    for v in 0..n{
        cur += select(e_t[v], v as u8, 0);
    }

    let mut route = vec![cur];
    for i in (0..k).rev() {

        let mut next = 0u8;
        for v in 0..n{
            next += select(cur == v as u8, preds[i][v], 0);
        }
        cur = next;
        route.push(cur);
    }

    (cost, route, no_route)
}

pub fn decode_route(route_backward: &[u8]) -> Vec<u8> {
    let mut r = route_backward.to_vec();
    r.dedup();
    r.reverse();
    r
}