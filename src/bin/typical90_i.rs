use std::{cmp::max, collections::btree_map::Values, f64::{self, consts::PI}, println, vec};
use std::io::{self,Read};
use proconio::input;

fn lower_bound(values:&[f64],target:f64) -> usize {
    let mut left = 0;
    let mut right = values.len();

    while left < right {
        let mid = (left + right) / 2;
        
        if values[mid] < target {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    left
}

fn main() {
    input! {
        n:usize,
        p:[(i32,i32);n]
    }
    let mut ans:f64 = 0.0;
    let mut ks:Vec<f64> = vec![];
    for p1 in p.clone() {
        for p2 in p.clone() {
            if p1 == p2{continue;}
            let point = ((p1.0-p2.0) as f64,(p1.1-p2.1) as f64);
            let mut j;
            if point.1 >= 0.0{
                let i = point.0 / (point.0*point.0+point.1*point.1).sqrt();
                j = i.acos() * 180.0 / PI;
            }
            else {
                let i = point.0 / (point.0*point.0+point.1*point.1).sqrt();
                j = 360.0 - (i.acos() * 180.0 / PI);
            }
            ks.push(j);
        }
        ks.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for i in 0..ks.len() {
            let target= if ks[i] + 180.0 >= 360.0 {ks[i] - 180.0}else{ks[i] + 180.0};
            let pos = lower_bound(&ks, target);
            let candidx1 = ks[i] - ks[pos%ks.len()].abs();
            let candidx1 = if candidx1 >= 180.0 {360.0 - candidx1} else{candidx1};
            //println!("{}",candidx1);
            let candidx2 = ks[i] - ks[(pos + ks.len() - 1) % ks.len()].abs();
            let candidx2 = if candidx2 >= 180.0 {360.0 - candidx2} else{candidx2};
            //println!("{}",candidx1);
            ans = ans.max(candidx1).max(candidx2);
        }
        ks = vec![];
    }
    println!("{}",ans);
}