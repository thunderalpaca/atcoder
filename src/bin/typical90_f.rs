use std::{char, collections::btree_map::IterMut, str::Chars, thread::ThreadId};
use proconio::input;
fn main() {
    input! {
        n:usize,
        k:usize,
        s:String
    }
    let s: Chars<'_>  = s.chars();
    let mut num:usize = 0;
    let mut item:char = 'a';
    for j in (0..k).rev() {
        num = tansaku(s.clone(),item,num,j);
        item = s.clone().nth(num).unwrap();
        num = num + 1;
        print!("{}",item)
    }
    /*while k > j {
        let mut i: usize = (n-k)+(j+1);
        let mut item: char = 'z';
        x = y;
        while x < i {
            //println!("{},{},{:#?}",s.clone().nth(i-1).unwrap_or('!'),i-1,item);
            let si = s.clone().nth(i-1);
            if si < Some(item){
                item = s.clone().nth(i-1).unwrap();
                y = i;
            }
            else if si == Some(item){
                y = i;
            }
            i = i-1;
        }
        top_alpha.push(item);
        j = j + 1;
    }*/

    fn tansaku(s_chars:Chars<'_>,back:char,start:usize,end:usize) -> usize{
        let mut j: usize = 0;
        let mut top_alpha = 'z';
        for i in (start..s_chars.clone().count()-end).rev() {
            //println!("{},{},{}",s_chars.clone().nth(i).unwrap(),top_alpha,back);
            if s_chars.clone().nth(i) < Some(top_alpha) /*&& s_chars.clone().nth(i) >= Some(back)*/ {
                top_alpha = s_chars.clone().nth(i).unwrap();
                j = i;
            }
            else if s_chars.clone().nth(i) == Some(top_alpha) {
                j = i;
            }
        }
        return j;
    }
}