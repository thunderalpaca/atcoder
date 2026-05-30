use proconio::input;
fn main() {
    input! {
        n:usize,
        a:[i32;n],
        q:usize,
        b:[i32;q]
    }
    let mut a:Vec<i32> = a.clone();
    a.sort();
    //println!("{},{},{:?},{:?}",n,q,a,b);
    for c in b {
        match a.binary_search(&c){
            Ok(index) => println!("{}",a[index]-c.abs()),
            Err(e) => 
                if n > e && e > 0{
                    if (a[e-1]-c).abs() < (a[e]-c).abs(){
                            println!("{}",(a[e-1]-c).abs())
                    }
                    else {
                            println!("{}",(a[e]-c).abs())
                    }
                } 
                else if e >= n{
                    println!("{}",(a[e-1]-c).abs())
                }
                else {
                    println!("{}",(a[e]-c).abs())
                }
        }
    }
}