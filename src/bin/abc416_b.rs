use std::char;
use std::ffi::CStr;
use proconio::marker::{Bytes, Chars};
use proconio::input;
fn main() {
    input! {
        s: String,
    }
    let mut s = s;
    let mut i: usize = 0;
    let mut back:char = '#';
    while i < s.len(){
        if(back == '#'&&s.chars().nth(i).unwrap() == '.'){
            s.remove(i);
            s.insert(i,'o');
            back = 'o';
        }
        if(s.chars().nth(i).unwrap() == '#'){
            back = '#';
        }
        i = i + 1;
    }
    println!("{}",s)
}