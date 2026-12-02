use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

pub const INF: u16 = 1 << 15 - 1;
pub type Graph = Vec<Vec<u16>>;


pub fn empty(n: usize) -> Graph {
    let mut g = vec![vec![INF; n]; n];
    for v in 0..n {
        g[v][v] = 0;
    }
    g
}

pub fn add_edge(g: &mut Graph, u: usize, v: usize, c:u16) {
    g[u][v] = c;
    g[v][u] = c;
}
pub fn add_directed(g: &mut Graph, u: usize, v: usize, cost: u16) {
    g[u][v] = cost;
}
pub fn source_vec(n: usize, s: usize) -> Vec<u16> {
    (0..n).map(|v| if v == s { 0 } else { INF }).collect()
}

pub fn target_onehot(n: usize, t: usize) -> Vec<bool> {
    (0..n).map(|v| v == t).collect()
}


// Some Test Graphs

pub fn straight_line(n: usize) -> Graph {
    let mut g = empty(n);
    for v in 0..n-1 {
        add_edge(&mut g, v, v+1, 1);
    }
    g
}

pub fn star_graph(n: usize) -> Graph {
    let mut g = empty(n);
    for v in 1..n {
        add_edge(&mut g, 0, v, 1);
    }
    g
}


pub fn size_4_graph() -> Graph {
    let mut g = empty(4);
    add_edge(&mut g, 0, 1, 1);
    add_edge(&mut g, 0, 3, 3);
    add_edge(&mut g, 1, 2, 2);
    add_edge(&mut g, 1, 3, 5);
    add_edge(&mut g, 2, 3, 1);
    g
}

pub fn size_8_graph() -> Graph {
    let mut g = empty(8);
    add_edge(&mut g, 0, 1, 1);
    add_edge(&mut g, 0, 3, 3);
    add_directed(&mut g, 1, 2, 2);
    add_edge(&mut g, 1, 3, 5);
    add_edge(&mut g, 2, 3, 1);
    add_edge(&mut g, 4, 7, 1);
    add_edge(&mut g, 0, 4, 2);
    add_directed(&mut g, 6, 7, 3);
    add_edge(&mut g, 3, 6, 5);
    add_directed(&mut g, 2, 7, 6);
    add_edge(&mut g, 0, 5, 2);
    add_edge(&mut g, 3, 5, 4);
    add_directed(&mut g, 4, 3, 7);
    add_edge(&mut g, 1, 4, 3);
    add_edge(&mut g, 2, 6, 1);
    g
}

pub fn random_graph(n: usize, e: usize, max_cost: u16, seed:u64) -> Graph {

    assert!(e <= n * (n - 1), "at most n*(n-1) directed edges fit");
    assert!(max_cost >= 1);
    assert!((n as u32 - 1) * (max_cost as u32) < (INF as u32), "a path could reach INF");
    
    let mut rng = StdRng::seed_from_u64(seed);
    let mut g = empty(n);
    let mut n_added = 0;
    while n_added < e {
        let u = rng.random_range(0..n);
        let v = rng.random_range(0..n);
        if u != v && g[u][v] == INF{
            add_directed(&mut g, u, v, rng.random_range(1..=max_cost));
            n_added += 1;
        }
    }
    g
}