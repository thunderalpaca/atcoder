use std::{print, vec};

use proconio::input;
fn main() {
    input! {
        n:usize,
        dcs:[(usize,usize,usize);n]
        //締切,期間,報酬
    }
    let mut profit:Vec<Vec<usize>> = vec![vec![0;n]];
    println!("{:?}",profit);
    for i in 1..n{
        let mut j:usize = 0;
        {
            j = dcs[i].1;
            if dcs[i].2 > profit[i-1][j] {
                profit[i][j] = dcs[i].2;
            }
        }

    }
    println!("{}",'a')
}