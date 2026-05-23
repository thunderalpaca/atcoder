use proconio::input;
fn main() {
    input! {
        n:i32,
        a:[i32;n],
        q:i32,
        b:[i32;q]
    }
    let mut a:Vec<i32> = a.clone();
    a.sort();
    //println!("{},{},{:?},{:?}",n,q,a,b);
    for c in b {
        match a.binary_search(&c){
            Ok(index) => println!("{}",a[index]-c.abs()),
            Err(e) => match e {
                1.. => if (a[e-1]-c).abs() < (a[e]-c).abs(){println!("{}",(a[e-1]-c).abs())} else {println!("{}",(a[e]-c).abs())},
                _ => println!("{}",(a[e]-c).abs())
            }
        }
    }
}