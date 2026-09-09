use std::{cmp::max, print, println, usize, vec};
use proconio::input;

fn minus(x:usize,y:usize) -> usize { 
    if x<y {0}
    else {x-y}
}
fn main() {
    input! {
        n:usize,
        dcs:[(usize,usize,usize);n]
        //締切,期間,報酬
    }
    let xxx: Vec<(usize,usize,usize)> = vec![(0,0,0)].concat(dcs.clone().);
    let dcs = dcs.clone().concat(xxx);
    dcs.clone().sort_by(|(a0,a1,_),(b0,b1,_)|{(if a0<=a1{0} else{a0-a1}).cmp(&if b0<=b1{0} else{b0-b1})});
    println!("{:?}",dcs);
    let mut profit:Vec<Vec<usize>> = vec![vec![0;5000];5000];
    for i in 1..n{
        for j in 1..5000 {
            if  j <= minus(dcs[i].0,dcs[i].1) && dcs[i].2 + profit[i][minus(dcs[i].0,dcs[i].1)] > profit[i-1][j]{
                profit[i][j] = dcs[i].2;
            }
            else{
                profit[i][j] = max(profit[i-1][j],profit[i][j-1])
            }
            
            if profit[i][j] != profit[i][j-1]{
                println!("{},{},{}",i,j,profit[i][j]);
            }
        }
        //println!("{:?}",profit[i]);
    }
    println!("{}","end");
}
