use std::{print, println, vec};
use itertools::Itertools;
use proconio::input;

fn main() {
    input! {
        n:usize
    }
    let mut out:Vec<usize> = vec![];
    
    for i in (1..n+1).rev() {
        let a = 0;
        let x = n/i;
        let y = n%i;
        let z =  (0..n-(i-1)*(a-1)).combinations(a);
        
        //combinations n-(k-1)*(α-1)Cα
        out.push(42%(10^9+7));
        println!("{}/{}={}...{}",n,i,x,y)
    }
    let it = (0..10).combinations(2);
    println!("{:?}",it);
}
