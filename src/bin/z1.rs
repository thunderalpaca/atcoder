use std::{usize, vec};
use num::{Complex,cast,traits::{Float, FloatConst, identities::{one,zero}}};
use proconio::input;
use std::time::Instant;
use std::f64::consts::PI;

pub struct Fft<T> {
    n: usize,
    r_indexes: Vec<usize>,
    w: Vec<Complex<T>>
}
impl<T: Float + FloatConst + std::fmt::Debug> Fft<T> {
    pub fn new() -> Self {
        Self {
            n: 0,
            r_indexes: vec![],
            w: vec![]
        }
    }

    pub fn setup(&mut self,n: usize) {
        let n_p2 = n.trailing_zeros();
        assert_eq!(n, 1 << n_p2, "len of n should be 2^x");

        self.n = n;
        self.r_indexes = self.calc_bit_reversed_indexes(n);
        self.w = self.calc_w(n);
    }

    fn calc_bit_reversed_indexes(&mut self,n: usize) -> Vec<usize> {
        let n_p2 = n.trailing_zeros();
        assert_eq!(n, 1 << n_p2, "len of n should be 2^x");
        let mut r_indexes = Vec::<usize>::with_capacity(n);
        let mut r_bit = 1 << n_p2;

        r_indexes.push(0);
        while r_bit > 2 {
            r_bit >>= 2;
            let len = r_indexes.len();
            for j in 0..len {
                r_indexes.push(r_indexes[j] | r_bit);
            }
            for j in 0..len {
                r_indexes.push(r_indexes[j] | r_bit << 1);
            }
            for j in 0..len {
                r_indexes.push(r_indexes[j] | r_bit | r_bit << 1);
            }
        }
        if r_bit == 2 {
            for j in 0..r_indexes.len() {
                r_indexes.push(r_indexes[j] | 1);
            }
        }
        return self.convert_indexes_as_inplace(r_indexes);
    }
    fn convert_indexes_as_inplace(&mut self,r_indexes:Vec<usize>) -> Vec<usize> {
        let mut nums = (0..r_indexes.len()).collect::<Vec<_>>();
        return (0..r_indexes.len())
            .map(|i| {
                let r_i = r_indexes[i];
                let swapped_r_i = (0..nums.len()).find(|&j| nums[j] == r_i).unwrap();
                nums.swap(i, swapped_r_i);
                swapped_r_i
            }).collect();
    }
    fn calc_w(&mut self,n:usize) -> Vec<Complex<T>> {
        let n_p2 = n.trailing_zeros();
        assert_eq!(n, 1 << n_p2, "len of n should be 2^x");
        let mut w:Vec<Complex<T>> = Vec::with_capacity(n+1);
        w.push(one());
        if n <= 2{
            if n == 2{
                w.push(cast(-1.0).unwrap());
            }
            w.push(one());
            return w;
        }
        let q = n >> 2;
        let h = n >> 1;
        for i in 1..q{
            w.push(self.calc_part_w(n,i));
        }
        w.push(-Complex::i());
        for i in q+1..h{
            let tmp = w[i-q];
            w.push(Complex::new(tmp.im,-tmp.re));
        }
        w.push(cast(-1.0).unwrap());
        for i in h+1..n{
            let tmp = w[i-h];
            w.push(Complex::new(-tmp.re, -tmp.im));
        }
        w.push(one());
        return w;
    }
    fn calc_part_w(&mut self,n:usize,seq:usize) -> Complex<T>{
        Complex::new(
            zero(),
            cast::<_,T>(-2.0).unwrap() * T::PI() / cast(n).unwrap() * cast(seq).unwrap(),
        )
        .exp()
    }
    fn process(&mut self,frames:&mut [Complex<T>]){
        let len = frames.len();
        let len_p2 = len.trailing_zeros();
        assert_eq!(len, 1 << len_p2, "len of frames should be 2^x");

        if len <= 1{
            return;
        } 
        if len != self.n{
            self.setup(len);
        }
        self.inner_process(frames);
    }
    fn inner_process(&mut self,x:&mut [Complex<T>]){
        let n = x.len();

        let mut calc_n = n;
        let mut calc_w_bit = 0;

        while calc_n > 4{
            let bf_n = calc_n;
            calc_n >>= 2;
            for i in 0..calc_n {
                let w_i = i << calc_w_bit;
                let (w1,w2,w3) = (self.w[w_i],self.w[w_i << 1],self.w[w_i * 3]);
                for bg_i in (0..n).step_by(bf_n) {
                    let i0 = bg_i + i;
                    let i1 = i0 + calc_n;
                    let i2 = i1 + calc_n;
                    let i3 = i2 + calc_n;
                    let xi0_p_xi2 = x[i0] + x[i2];
                    let xi0_m_xi2 = x[i0] - x[i2];
                    let xi1_p_xi3 = x[i1] + x[i3];
                    let xi1_m_xi3 = x[i1] - x[i3];
                    let xi1_m_xi3_i = Complex::new(-xi1_m_xi3.im,xi1_m_xi3.re);
                    x[i0] = xi0_p_xi2 + xi1_p_xi3;
                    x[i1] = (xi0_m_xi2 + xi1_m_xi3_i) * w1;
                    x[i2] = (xi0_m_xi2 + xi1_m_xi3) * w2;
                    x[i3] = (xi0_m_xi2 + xi1_m_xi3_i) * w3;
                }
            }
            calc_w_bit += 2;
        }

        if calc_n == 4{
            for i0 in (0..n).step_by(calc_n){
                let i1 = i0 + 1;
                let i2 = i1 + 1;
                let i3 = i2 + 1;
                let xi0_p_xi2 = x[i0] + x[i2];
                let xi0_m_xi2 = x[i0] - x[i2];
                let xi1_p_xi3 = x[i1] + x[i3];
                let xi1_m_xi3 = x[i1] - x[i3];
                let xi1_m_xi3_i = Complex::new(-xi1_m_xi3.im,xi1_m_xi3.re);
                x[i0] = xi0_p_xi2 + xi1_p_xi3;
                x[i1] = xi0_m_xi2 + xi1_m_xi3_i;
                x[i2] = xi0_m_xi2 + xi1_m_xi3;
                x[i3] = xi0_m_xi2 + xi1_m_xi3_i;
            }
        }
        else{
            for i in (0..n).step_by(calc_n){
                let e_i = i;
                let o_i = i + 1;
                let x_e = x[e_i] + x[o_i];
                let x_o = x[e_i] - x[o_i];
                x[e_i] = x_e;
                x[o_i] = x_o;
            }
        }

        for (i,&r) in self.r_indexes.iter().enumerate(){
            x.swap(i, r);
        }
    }
}


fn main() {
    //512,16000,2400
    input! {
        flame_len:usize,
        samplerate:usize,
        hz:i32,
    }
    let mut sin_curve: Vec<Complex<f64>> = (0..flame_len)
        .map(|a| (a as f64) * 2.0 * PI * (hz as f64) / (samplerate as f64))
        .map(|a| Complex::new(a.sin(), 0.0))
        .collect();

    let size = flame_len.next_power_of_two();
    let mut fft = Fft::<f64>::new();
    fft.setup(size);

    let start = Instant::now();
    fft.process(&mut sin_curve);
    let rslt = sin_curve;
    let end = start.elapsed();

    let time = (end.as_secs() * 1000_000_000) + (end.subsec_nanos() as u64);
    println!("time: {:?}", time);

    let spectrum = &rslt[..(size / 2 as usize)];

    let (max_index, max) =
        spectrum
            .iter()
            .enumerate()
            .fold((usize::MIN, f64::MIN), |(i_a, a), (i_b, &b)| {
                if b.norm() > a {
                    (i_b, b.norm())
                } else {
                    (i_a, a)
                }
            });
    let max_hz: f64 = (((max_index) * samplerate) as f64) / (size as f64);

    println!("flame_len: {:?}", flame_len); // = 400;
    println!("rslt len: {:?}", rslt.len()); // = 256 (= 512/2);
    println!("max index: {:?}", max_index);
    println!("max rslt: {:?}", max);
    //誤差(samplerate / size)Hz 
    println!("max hz: {:?}", max_hz); // = 2000 - (31+1) <= max_hz <= 2000 + (31+1)

    
}
//https://github.com/yoshikawasan/fft-rust-study/blob/4faa3add81c45099d2df632bf40db03f3317cdd7/src/lib.rs