use std::{cmp::min, i32};
use proconio::input;
fn main() {
    input! {
        n:usize,
        s:String
    }
    println!("{}",min(tansaku(&n,&s,'A'),tansaku(&n,&s,'B')));

    fn tansaku(n:&usize,s:&String,a_or_b:char) -> i64{
        let mut i:usize = 0;
        let mut count:i64 = 0;
        let mut now:i64 = 0;
        let s = s.chars().collect::<Vec<char>>();
        while i < n * 2 {
            if s[i] == a_or_b{
                count = count + (i as i64 - now).abs();
                now = now + 2;
            }
            //println!("{},{},{},{}",count,now,s.chars().nth(i).unwrap(),i);
            i = i + 1;
        }
        return count;
    }
}