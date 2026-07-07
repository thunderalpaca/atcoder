use std::{mem::{self, swap}, num::FpCategory::Zero, path, str::Chars, usize};
use proconio::{input, marker::Usize1};
fn main() {
    input! {
        n:usize,
        s:String
    }
    let mut s:Chars = s.chars();
    let mut dp:Vec<Vec<i128>> = vec![vec![]];
    for i in 0..n {
        match s.nth(i).unwrap() {
            'a' => (),
            't' => (),
            'c' => (),
            'o' => (),
            'd' => (),
            'e' => (),
            'r' => (),
            _ => ()
        }
    }
}