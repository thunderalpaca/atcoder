use std::{mem::{self, swap}, num::FpCategory::Zero, path, str::Chars, usize};
use proconio::{input, marker::Usize1};
fn main() {
    input! {
        n:usize,
        s:String
    }
    let mut s:Chars = s.chars();
    let mut memo:Vec<Vec<usize>> = vec![vec![],vec![],vec![],vec![],vec![],vec![],vec![]];
    for i in 0..n {
        match s.clone().nth(i).unwrap() {
            'a' => memo[0].push(i),
            't' => memo[1].push(i),
            'c' => memo[2].push(i),
            'o' => memo[3].push(i),
            'd' => memo[4].push(i),
            'e' => memo[5].push(i),
            'r' => memo[6].push(i),
            _ => ()
        }
    }
    println!("{:?}",memo);
    let mut path:Vec<usize> = vec![0,0,0,0,0,0,0];
    println!("{}",tansaku(memo.clone(),path.clone(),0).1%100000007);
    fn tansaku(memo:Vec<Vec<usize>>,path:Vec<usize>,now:usize) -> (Vec<usize>,i64){
        let mut path = path;
        let mut j;
        let mut i:i64 = 0;
       
        if now < 6 {
            for _ in 0..memo[now].len() {
                path[now] = path[now]+ 1;
                println!("{},down,{:?},{}",i,path,now,);
                (path,j) = tansaku(memo.clone(),path.clone(),now+1);
                i = j + i;
            }
        }
        else {
            println!("{}",path[now-1]);
            path[now] = memo[now].iter().filter(|x: &&usize| *x > &memo[now-1][path[now-1]]).count();
            println!("{}",path[now]);
            i = i + path[now] as i64;
            println!("{},up,{:?},{},{}",i,path,now,memo[now][path[now]-1]);
        }
        return (path,i);
    }
}