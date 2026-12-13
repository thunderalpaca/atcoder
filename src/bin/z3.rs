use core::panic;
use std::{error::Error, io, print, println, process, result, usize, vec};
use num::{Complex,cast,traits::{Float, FloatConst, identities::{one,zero}}};
use std::time::Instant;
use std::f64::consts::PI;
use proconio::input;

fn csv_output(n:usize,x:f64,y:f64) -> Result<(), Box<dyn Error>> {
    let mut wtr = csv::Writer::from_path("hoge.csv")?;
    wtr.write_record(["x", "y"])?;
    for i in 0..n {
        wtr.write_record(&[i.to_string(),((i as f64 * x).sin() * y).to_string()])?;
    }
    wtr.flush()?;
    Ok(())
}

fn main() {
    input! {
        n:usize,
        x:f64,
        y:f64
    }
    if let Err(err) = csv_output(n,x,y) {
        process::exit(1);
    }
}