use std::{print, println, vec};
use itertools::Itertools;
use proconio::input;

fn main() {
    input! {
        n:usize
    }
    let mut out:Vec<usize> = vec![];
    
    for i in 1..n {
        let a = n/i;
        let b =  (0..(n-(i-1)*(a-1))).combinations(a);
        //combinations n-(k-1)*(α-1)Cα
        println!("{:?}",b);
        out.push(b.count()%(10^9+7));
        
    }
    println!("");
    println!("{:?}",out)
}
