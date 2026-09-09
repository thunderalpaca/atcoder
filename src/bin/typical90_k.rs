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
    }
    let input: Vec<(usize,usize,usize)> = dcs;
    let mut dcs: Vec<(usize,usize,usize)> = vec![(0,0,0)];
    dcs.extend(input);
    //dcs.sort_by(|(a0,a1,_),(b0,b1,_)|{(if a0<=a1{0} else{a0-a1}).cmp(&if b0<=b1{0} else{b0-b1}).then(a1.cmp(b1))});
    dcs.sort_by(|(a0,a1,_),(b0,b1,_)|{a0.cmp(b0).then(b1.cmp(a1))});
    //println!("{:?}",dcs);
    let mut profit:Vec<Vec<usize>> = vec![vec![0;5001];5001];
    for i in 1..n+1{
        //let mut flag:bool = true;
        if dcs[i].0 >= dcs[i].1{
            for j in 1..5001 {
                if j > dcs[i].1 && j <= dcs[i].0+1 && dcs[i].2 + profit[i-1][j-dcs[i].1] > profit[i-1][j]{
                    profit[i][j] = dcs[i].2 + profit[i-1][j-dcs[i].1];
                    //flag = false;
                }
                else {
                    profit[i][j] = max(profit[i-1][j],profit[i][j-1]);
                    //flag = true;
                }
                /*if profit[i][j] != profit[i][j-1]{
                    if flag {println!("y:{},x:{},→↓p:{}→{}",i,j,profit[i][j-1],profit[i][j]);}
                    else {println!("y:{},x:{},+=p:{}→{}",i,j,profit[i][j-1],profit[i][j]);}
                }*/
            }
        }
        //else {profit[i]=profit[i-1].clone();} 
        //println!("{:?}",profit[i]);
    }
    println!("{}",profit[n][5000]);
}
