use proconio::input;

fn main() {
    input! {
        n:usize,
        l:i32,
        k:i32,
        a:[i32;n]
    }
    
    let a =vec![a,vec![l]].concat();
    let mut yokans = Vec::new();
    let mut maenokirekomi=0;
    for kireme in a{
        yokans.push(kireme - maenokirekomi);
        maenokirekomi = kireme;
    }
    let mut high = l;
    let mut low = 0;

    while high-low > 1{    
        let mid = (low + high)/2;
        let mut end = 0;
        let mut count = 0;
        //println!("low={},high={},mid={}",low,high,mid);
        for yokan in &yokans {
            end += yokan;
            //println!("yokan={},end={},count={}",yokan,end,count);
            if end >= mid{
                count += 1;
                end = 0;
            }
        }
        if count > k {
            low = mid;
            //println!("count > k")
        }
        else {
            high = mid;
            //println!("count <= K")
        }
    }
    println!("{}",low)
}