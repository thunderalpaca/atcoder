use std::vec;

use proconio::{input, marker::Bytes};
fn main() {
    input! {
        n:usize,
        r:[[usize; 2];n-1]
    }
    let mut roads: Vec<Vec<usize>> = vec![vec![];n];
    {
        let mut i:usize = 0;
        while i < n - 1 {
            roads[r[i][0] - 1].push(r[i][1]);
            roads[r[i][1] - 1].push(r[i][0]);
            i = i + 1;
        }
    }
    for a in &roads {
        println!{""};
        for b in a {
            print!{"{}",b};
        }
    }
    println!{""};
    let startpoint:Vec<usize> = tansaku(1, &roads);
    println!("{}",tansaku(startpoint[1], &roads)[0]);


    fn tansaku(s: usize,road: &Vec<Vec<usize>>) -> Vec<usize> { 
        println!{""};
       let mut deadend: Vec<Vec<usize>> = vec![vec![]];
        let mut path: Vec<usize> = vec![s]; 
        'end: loop{
            let mut i:usize = 0;
            let city = path[path.len() - 1];
            'search: while i < road[city-1].len(){   
                if deadend.contains(&vec![path.len() + 1,road[city-1][i]]) == false && path.contains(&road[city-1][i]) == false {
                    println!("{} {} {}",city,road[city-1][i],path.len());
                    path.push(road[city-1][i]);
                    break 'search;
                }
                i = i + 1;
            }
            if i >= road[city-1].len() {
                deadend.push(vec![path.len(),city]);
                path.pop();
                if path.len() == 0{
                    break 'end;
                }
            }
        }
        deadend.sort();
        for c in &deadend {
            println!{""};
            for d in c {
                print!{"{} ",d};
            }
        }
        println!{""};
        return deadend[deadend.len()-1].clone()
    }
}
