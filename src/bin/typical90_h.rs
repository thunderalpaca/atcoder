use std::{mem::{self, swap}, num::FpCategory::Zero, ops::Not, path, str::Chars, usize};
use proconio::{input, marker::Usize1};
fn main() {
    input! {
        n:usize,
        s:String
    }
    let mut _mod = 1000000007;
    let mut atcoder:Chars = "atcoder".chars();
    let mut s:Chars = s.chars();
    let mut dp:Vec<Vec<i32>> = vec![vec![0;8];100001];
    //println!("{:?},{:?}",atcoder,s);
    dp[0][0] = 1;
    for i in 0..n {
        for j in 0..8  {
            dp[i + 1][j] += dp[i][j];
            if j == 7 {continue}
            else if s.clone().nth(i).unwrap() == atcoder.clone().nth(j).unwrap() {
                dp[i + 1][j + 1] += dp[i][j];
            }
        }
        for j in 0..8 {dp[i + 1][j] %= _mod;}
    }
    println!("{}",dp[n][7]);
}