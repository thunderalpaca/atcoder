use core::panic;
use std::{print, println, usize, vec};

use proconio::input;

fn path(index:usize,roads:&Vec<Vec<(usize,usize)>>,town_v:&Vec<bool>) -> usize {
    for ways in roads[index].clone() {
        if town_v[ways.0] {
            if ways.1 <= roads[ways.0][0].1{
                return ways.0;
            }
            else{
                return 0;
            }
            
        }
    }
    return 0;
}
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
        roads[i].sort_by(|(_,a),(_,b)|a.cmp(&b));
    }

    let mut town_v:Vec<bool> = vec![true;n];
    let mut town_s:Vec<usize> = vec![0;n];
    let mut town_q:Vec<(usize,usize)> = vec![];
    let mut index:usize = 1;
    let mut time:usize = 0;
    town_v[1] = false;
    town_q.extend(roads[index].iter());
    while true {
        
        if town_v[town_q[0].0] && (if town_q[0].0 < roads[town_q[0].0][0].0 {if town_q[0].1 < roads[town_q[0].0][0].1 {true}else{false}}else {if town_q[0].1 < roads[town_q[0].0][0].1{true}else{false}}){
            town_s[town_q[0].0] = town_q[0].1 + town_s[index];
            town_v[town_q[0].0] = false;
            town_q.extend(roads[town_q[0].0].iter());
            town_q.sort_by(|(_,a),(_,b)|a.cmp(&b));
        }

    }
}