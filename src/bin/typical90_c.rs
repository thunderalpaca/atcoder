use std::vec;

use proconio::input;
fn main() {
    input! {
        n:usize,
        r:[[i32; 1];n]
    }
    let mut road: Vec<Vec<i32>> = vec![vec![0];n];
    for temp in r {
        
        road.insert(temp[0] as usize, road[temp[0] as usize].push(temp[1]));
    }

    

}
