use std::{print, println, vec};
use proconio::input;

fn ac() { 

}
fn main() {
    input! {
        n:usize,
        dcs:[(usize,usize,usize);n]
        //締切,期間,報酬
    }
    let xxx:Vec<usize,usize,usize> = (0,0,0);
    let dcs = dcs.clone();
    dcs.clone().sort_by(|(a0,a1,_),(b0,b1,_)|{(if a0<=a1{0} else{a0-a1}).cmp(&if b0<=b1{0} else{b0-b1})});
    println!("{:?}",dcs);
    let mut profit:Vec<Vec<usize>> = vec![vec![0;n];n];
    for i in 1..n{
        profit[i] = profit[i-1].clone();
        let s = dcs[i].2 + profit[i][if dcs[i].0<=dcs[i].1{0} else if dcs[i].0-dcs[i].1 >= profit[i].len(){profit.len()-1} else{dcs[i].0-dcs[i].1}];
        if s > (if profit[i-1].len() <= dcs[i].0{*profit[i-1].clone().last().unwrap()} else{profit[i-1][dcs[i].0]}) {
            if profit[i].len() > dcs[i].0 {_ = profit[i].split_off(dcs[i].0+1)}
            let l = profit[i].len();
            println!("{},{},{}",i,s,l);
            if l < dcs[i].0{profit[i].extend(vec![s;dcs[i].0-l])}
        }
        println!("{:?}",profit[i])
    }
    //println!("{:?}",profit);
    println!("{}",profit[n-1][profit[n-1].len()-1]);
}
