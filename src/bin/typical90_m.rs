use std::{print, println, vec};

use proconio::input;
fn main() {
    input! {
        n:usize,
        m:usize,
        abc:[(usize,usize,usize);m]
    }
    let mut roads:Vec<Vec<(usize,usize)>> = vec![vec![];m+1];
    for i in abc {
        roads[i.0].push((i.1,i.2));
        roads[i.1].push((i.0,i.2));
    }
    for i in 0..m {
        roads[i].sort();
    }

    let mut townV:Vec<bool> = vec![true;0];
    let mut townS:Vec<usize> = vec![0;n];
    while true {
        
    }
}