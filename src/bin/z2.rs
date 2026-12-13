use core::panic;
use std::{error::Error, f64::consts::PI, io, print, println, process, result, usize, vec};
use num::{Complex, cast, complex::ComplexFloat, traits::{Float, FloatConst, float, identities::{one,zero}}};
use proconio::input;
//use csv::{self, Reader};

/*fn csv_input() -> Result<(),Box<dyn Error>>{
    let mut rdr = csv::Reader::from_path("hoge.csv")?;
    for result in rdr.records() {
        let record = result?;
        println!("{:?}",record)
    }
    Ok(())
}*/

pub struct Fft<T> {
    n: usize,
    a: Vec<Complex<T>>
}
impl<T: Float + FloatConst + std::fmt::Debug> Fft<T> {
    pub fn new() -> Self {
        Self {
            n: 0,
            a: vec![]
        }
    }

    pub fn input(&mut self,n:usize,a:Vec<Complex<T>>) {
        self.n = n;
        self.a = a;
    }

    pub fn run(&mut self,n:usize,a:Vec<Complex<T>>) -> Vec<Complex<T>>{
        let mut a = a;
        let theta = 2.0*PI/(n as f64);
        let mut m:usize=0;
        let mut mh:usize=1;
        let mut i:usize=0;
        let mut j:usize=1;
        let mut k:usize=0;
        let mut irev:usize=0;
        let mut w:Complex<T>;
        let mut x:Complex<T>;
        
        while j < n - 1 {
            k = n >> 1;
            {
                let mut i = i; 
                while k > i {
                    i ^= k;
                    k >>= 1;
                }
            }
            if j < i {
                x=a[j];
                a[j]=a[i];
                a[i]=x;
            }
            j = j + 1;
        }
        while m <= n {
            irev = 0;
            i = 0;
            while i < n {
                w = Complex::new(cast((theta*irev as f64).cos()).unwrap(),cast((theta*irev as f64).sin()).unwrap());
                k = n >> 2;
                {
                    let mut irev= irev;
                    while k > irev {
                        irev ^= k;
                        k >>= 1;
                    }
                }
                j = i;
                while j < (mh + i) {
                    k = j + mh;
                    x = Complex::new(a[j].re - a[k].re,a[j].im - a[k].im);
                    a[j] = Complex::new(a[j].re + a[k].re,a[j].im + a[k].im);
                    a[k] = Complex::new(w.re * x.re - w.im * x.im, w.re * x.im + w.im * x.re);
                    j = j + 1;
                }
                i = i + m;
            }
            mh = m;
            m = mh;
            m <<= 1;
        }

        return a;
    }
    
}

fn main() {
    //if let Err(err) = csv_input() {panic!()}
    input! {
        f_len:usize,
        rate:usize,
        hz:i32,
    }
    println!("ok");
    let mut sin_curve: Vec<Complex<f64>> = (0..f_len)
        .map(|a| (a as f64) * 2.0 * PI * (hz as f64) / (rate as f64))
        .map(|a| Complex::new(a.sin(), 0.0))
        .collect();
    let n = f_len.next_power_of_two();
    let mut fft = Fft::<f64>::new();
    println!("{:?}",fft.run(n, sin_curve))
}