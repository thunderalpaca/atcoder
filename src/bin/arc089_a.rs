use proconio::input;
fn main() {
    input! {
        n:usize,
        t_input:[(i32,i32,i32);n]
    }
    let mut i:usize = 0;
    let mut t:Vec<(i32,i32,i32)> = vec!((0,0,0));
    t.extend(t_input.clone());
    'end:while i < n{
        let dis:i32 = (t[i+1].0-t[i].0)-((t[i].1-t[i+1].1).abs()+(t[i].2-t[i+1].2).abs());
        //println!("{},{},{},{},{}",(t[i].1-t[i+1].1).abs(),(t[i].2-t[i+1].2).abs(),t[i+1].0-t[i].0,dis,i);
        match dis{
            1.. =>{if dis%2!=0{println!("No");break 'end}},
            0 => (),
            ..0 =>{println!("No");break 'end},
            _ => panic!()
        }
        i = i+1;
    }
    if i==n{
       println!("Yes") 
    }   
}