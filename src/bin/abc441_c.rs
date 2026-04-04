use std::cmp::Reverse;
use proconio::input;
fn main() {
    input! {
        n:usize,
        k:usize,
        x:usize,
        a:[usize;n]
    }
    let mut a = a;
    a.sort_by(|a,b | a.cmp(&b).reverse());
    let mut i: usize = n-k;
    let mut ml: usize = 0;
    while ml < x && i < n {
        ml = ml + a[i as usize];
        i = i + 1;
        //println!("{},{}",ml,i)
    }
    if ml < x{
        println!("{}",-1);
    }
    else{
        println!("{}",i);
    }
}
