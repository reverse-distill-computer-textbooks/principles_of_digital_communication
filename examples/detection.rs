//! Binary antipodal Gaussian detection. The Q approximation is not a tiny-tail oracle.
pub fn threshold(a:f64,sigma:f64,p:f64,map_rule:bool) -> Result<f64,&'static str> {
    if !(1e-6..=1e6).contains(&a) || !(1e-6..=1e6).contains(&sigma) || !(p>0. && p<1.) {
        return Err("use amplitude and sigma in [1e-6,1e6] and a strict prior");
    }
    Ok(if map_rule {sigma*sigma/(2.*a)*((-p).ln_1p()-p.ln())} else {0.})
}

fn q(z:f64) -> f64 {
    // A&S 26.2.17 polynomial approximation for the standard normal tail;
    // maximum absolute approximation error about 7.5e-8.
    if z == 0. {return 0.5}
    let x = z.abs();
    let t = 1./(1.+0.2316419*x);
    let y = (-0.5*x*x).exp()/(2.*std::f64::consts::PI).sqrt()
        * t*(0.319381530+t*(-0.356563782+t*(1.781477937+t*(-1.821255978+t*1.330274429))));
    if z<0. {1.-y} else {y}
}

pub fn error(a:f64,sigma:f64,p:f64,map_rule:bool) -> Result<f64,&'static str> {
    let t=threshold(a,sigma,p,map_rule)?;
    Ok(p*q((a-t)/sigma)+(1.-p)*q((a+t)/sigma))
}

fn main() {
    println!("p_plus  MAP threshold  MAP error  ML error");
    for p in [0.10,0.25,0.50,0.75,0.90] {
        println!("{p:.2} {:14.5} {:10.5} {:9.5}", threshold(1.,1.,p,true).unwrap(),
                 error(1.,1.,p,true).unwrap(),error(1.,1.,p,false).unwrap());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn midpoint(f:impl Fn(f64)->f64,lo:f64,hi:f64)->f64 {
        let h=(hi-lo)/4096.;
        h*(0..4096).map(|k|f(lo+(k as f64+0.5)*h)).sum::<f64>()
    }
    #[test]
    fn weighted_density_integrals() {
        for sigma in [0.5,1.,2.] {
            for a in [0.25,0.75,1.5,3.] {
                for p in [0.03,0.10,0.25,0.5,0.8,0.97] {
                    let gaussian=|x:f64,m:f64|(-0.5*((x-m)/sigma).powi(2)).exp()
                        /(sigma*(2.*std::f64::consts::PI).sqrt());
                    let (lo,hi)=(-a-10.*sigma,a+10.*sigma);
                    for use_map in [true,false] {
                        let t=threshold(a,sigma,p,use_map).unwrap().clamp(lo,hi);
                        let referr=p*midpoint(|x|gaussian(x,a),lo,t)
                            +(1.-p)*midpoint(|x|gaussian(x,-a),t,hi);
                        assert!((error(a,sigma,p,use_map).unwrap()-referr).abs()<2e-6);
                    }
                    assert!(error(a,sigma,p,true).unwrap()<=error(a,sigma,p,false).unwrap()+1.5e-7);
                }
            }
        }
    }
    #[test]
    fn fixed_example_and_validation() {
        assert!((error(1.,1.,0.5,true).unwrap()-0.158655253931457).abs()<7.5e-8);
        assert!((threshold(1.,1.,0.1,true).unwrap()-3_f64.ln()).abs()<1e-14);
        assert!(error(1.,0.,0.5,true).is_err());
        assert!(error(1.,1.,1.,true).is_err());
    }
}
