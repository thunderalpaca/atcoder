use proconio::input;

fn main() {
    input! {
        n:usize
    }
    if (n%2)>0{
        return;
    }
    // if (n==2){
    //     println!("()");
    //     return;
    // }
    let mut i= 0b1;
    while i < 2_i32.pow(n as u32 - 2){
        println!("AA");
        let mut nest = 0b0;
        let mut j = 0b0;
        'nestcount: while j < n{
            let i = (i << 1) + 0b1;
            if 0b1 == (i >> j) & 0b1{
                nest += 1;
                //println!("+1,{:b},{:b}",j,i);
            }
            else{
                nest -= 1;
                //println!("-1,{:b},{:b}",j,i);
            }
            if nest < 0{
                break 'nestcount;
            }
            j += 0b1;
        }
        if nest == 0{
            let n = n-2;
            let text = format!("{i:0>n$b}");
            let text = text.replace("0", "(").replace("1", ")");
            println!("({})",text)
        }
        i += 0b1;
    }
}