use std::println;
use proconio::input;
fn main() {
    input! {
        n:usize,
        a:[usize;n],
        b:[usize;n]
    }
    let mut m:usize = 0;
    let mut a:Vec<usize> = a.clone();
    let mut b:Vec<usize> = b.clone();
    a.sort();
    b.sort();
    for u in 0..n {
        m = a[u].abs_diff(b[u]) + m;
    }
    println!("{}",m)
}