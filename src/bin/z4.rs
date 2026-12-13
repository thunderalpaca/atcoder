use core::panic;
use std::error::Error;
use std::f64::consts::PI;

fn fft(n: usize, theta: f64, ar: &mut [f64], ai: &mut [f64]) {
    let mut i: usize = 0;

    for j in 1..n.saturating_sub(1) {
        let mut k = n >> 1;
        loop {
            i ^= k;
            if k <= i {
                break;
            }
            k >>= 1;
        }
        if j < i {
            ar.swap(j, i);
            ai.swap(j, i);
        }
    }

    let mut mh = 1;
    while (mh << 1) <= n {
        let m = mh << 1;
        let mut irev: usize = 0;
        let mut ii = 0;
        while ii < n {
            let wr = (theta * (irev as f64)).cos();
            let wi = (theta * (irev as f64)).sin();

            let mut kk = n >> 2;
            loop {
                irev ^= kk;
                if kk <= irev {
                    break;
                }
                kk >>= 1;
            }

            for jj in ii..(mh + ii) {
                let k2 = jj + mh;
                let xr = ar[jj] - ar[k2];
                let xi = ai[jj] - ai[k2];
                ar[jj] += ar[k2];
                ai[jj] += ai[k2];
                ar[k2] = wr * xr - wi * xi;
                ai[k2] = wr * xi + wi * xr;
            }
            ii += m;
        }
        mh = m;
    }
}

fn main() {
    let n:usize=0;
    let theta = 2.0 * PI / (n as f64);
    let mut ar = vec![0.0f64; n];
    let mut ai = vec![0.0f64; n];
    fft(n, theta, &mut ar, &mut ai);
    for j in 0..n {
        println!("{} {}", ar[j], ai[j]);
        println!("{}", ar[j] * ar[j] + ai[j] * ai[j]);
    }
}