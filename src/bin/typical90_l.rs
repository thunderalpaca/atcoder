use core::panic;
use std::{println, vec};
use proconio::input;

trait Hoge {
    fn hoge(&self,x:usize,y:usize,z:usize) -> usize;
}
impl Hoge for Vec<Vec<usize>> {
    fn hoge(&self,x:usize,y:usize,z:usize) -> usize {
        match z {
            0 => self[x-1][y],
            1 => self[x][y-1],
            2 => self[x+1][y],
            3 => self[x][y+1],
            _ => panic!()
        }
    }
}

fn main() {
    input! {
        h:usize,
        w:usize,
        q:usize
    }
    let mut t: Vec<Vec<usize>> = vec![vec![];q];
    let mut grid: Vec<Vec<usize>> = vec![vec![0;2002];2002];
    let mut net: Vec<Vec<usize>> = vec![vec![];1];
    let mut max: usize = 0;
    for i in 0..q {
        input! {
            t0: usize
        }
        t[i].push(t0);
        for _ in 0..t0*2 {
            input! {
                tn: usize
            }
            t[i].push(tn);
        }
    }

    for i in 0..q {
        if t[i][0] == 1 {
            let mut paints:Vec<usize> = vec![];
            for j in 0..4 {
                if grid.hoge(t[i][1], t[i][2], j) != 0 {
                    paints.push(grid.hoge(t[i][1], t[i][2], j));
                }
            }
            paints.sort();
            paints.dedup();
            if paints.len() == 0 {
                max = max + 1;
                grid[t[i][1]][t[i][2]] = max;
                net.push(vec![]);
                println!("x{},y{},p{}",t[i][1],t[i][2],max);
            }
            else {
                grid[t[i][1]][t[i][2]] = paints[0];
                println!("x{},y{},p{:?}",t[i][1],t[i][2],paints);
                for j in paints.clone() {
                    for k in net[j].clone() {
                        if !paints.contains(&k) {
                            paints.push(k);
                        }
                    }
                }
                println!("1layer{:?}",paints);
                for j in paints.clone() {
                    for k in paints.clone() {
                        if !net[j].contains(&k) && j != k{
                            net[j].push(k);
                            println!("j{},k{}",j,k)
                        }
                    }
                }
            }
            
        }
        else if (grid[t[i][1]][t[i][2]] != 0) && (grid[t[i][3]][t[i][4]] != 0){
            let mut hoge:(usize,usize);
            hoge = (grid[t[i][1]][t[i][2]],grid[t[i][3]][t[i][4]]);
            
            if hoge.0 == hoge.1 || net[hoge.0].contains(&hoge.1) || net[hoge.1].contains(&hoge.0){
                //println!("Yes");
                println!("0x{},y{},1x{},y{},0p{},1p{},net:Yes",t[i][1],t[i][2],t[i][3],t[i][4],hoge.0,hoge.1);
            }
            else {
                //println!("No")
                println!("0x{},y{},1x{},y{},0p{},1p{},net:No",t[i][1],t[i][2],t[i][3],t[i][4],hoge.0,hoge.1);
            }
        }
        else {
            //println!("No")
        }
    }
}