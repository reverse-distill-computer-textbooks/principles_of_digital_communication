//! Globally minimize scalar squared error over contiguous histogram cells.
#[derive(Debug)]
pub struct Quantizer {
    pub spans: Vec<(usize,usize)>,
    pub levels: Vec<f64>,
    pub mse: f64,
}

pub fn fit(xs: &[i64], ws: &[i64], bins: usize) -> Result<Quantizer,&'static str> {
    let n = xs.len();
    if bins == 0 || bins > n || n > 256 || ws.len() != n {
        return Err("need 1 <= bins <= histogram size <= 256");
    }
    if xs.iter().any(|x| !(-1000..=1000).contains(x)) || xs.windows(2).any(|v| v[0]>=v[1]) {
        return Err("values must be distinct ascending integers in ±1000");
    }
    if ws.iter().any(|w| !(1..=1000).contains(w)) {
        return Err("weights must be integers in 1..1000");
    }
    let mut mom = vec![(0,0,0);n+1];
    for (i,(&x,&w)) in xs.iter().zip(ws).enumerate() {
        let (m,s,q)=mom[i];
        mom[i+1]=(m+w,s+w*x,q+w*x*x);
    }
    let stats = |i:usize,j:usize| {
        let (a,b,c)=mom[i];
        let (x,y,z)=mom[j];
        let (w,s,q)=(x-a,y-b,z-c);
        (s as f64/w as f64,(w*q-s*s) as f64/w as f64)
    };
    let mut row=vec![f64::INFINITY;n+1];
    row[0]=0.0;
    let mut pivots=vec![vec![0;n+1];bins+1];
    for (k,pivot) in pivots.iter_mut().enumerate().skip(1) {
        let mut next=vec![f64::INFINITY;n+1];
        for end in k..=n {
            for (start,&prior) in row.iter().enumerate().take(end).skip(k-1) {
                let d=prior+stats(start,end).1;
                if d<next[end] {
                    next[end]=d;
                    pivot[end]=start;
                }
            }
        }
        row=next;
    }
    let mut end=n;
    let mut spans=vec![];
    for k in (1..=bins).rev() {
        let start=pivots[k][end];
        spans.push((start,end));
        end=start;
    }
    spans.reverse();
    let levels=spans.iter().map(|&(i,j)|stats(i,j).0).collect();
    Ok(Quantizer{spans,levels,mse:row[n]/mom[n].0 as f64})
}

fn main() {
    for k in [1,2,3] {
        let q=fit(&[-6,-5,-1,0,1,8],&[1,1,5,8,5,2],k).unwrap();
        let lv=q.levels.iter().map(|x| format!("{x:.6}")).collect::<Vec<_>>().join(", ");
        println!("{k} bins: levels [{lv}]; mse {:.6}",q.mse);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn direct_cost(xs:&[i64],ws:&[i64],edges:&[usize])->f64 {
        edges.windows(2).map(|e| {
            let (a,b)=(e[0],e[1]);
            let w=ws[a..b].iter().sum::<i64>() as f64;
            let center=(a..b).map(|i|xs[i]*ws[i]).sum::<i64>() as f64/w;
            (a..b).map(|i|ws[i] as f64*(xs[i] as f64-center).powi(2)).sum::<f64>()
        }).sum::<f64>() / ws.iter().sum::<i64>() as f64
    }

    #[test]
    fn exhaustive_partitions() {
        let xs=[-7,-3,0,2,10];
        for num in 0..243 {
            let mut ws=[0;5];
            for (i,w) in ws.iter_mut().enumerate() {
                *w=[1,2,5][(num/3usize.pow(i as u32))%3];
            }
            for k in 1..=5 {
                let mut best=f64::INFINITY;
                for mask in 0..16u32 {
                    if mask.count_ones() as usize != k-1 { continue; }
                    let mut edges=vec![0];
                    for j in 1..5 { if mask & (1<<(j-1)) != 0 { edges.push(j); } }
                    edges.push(5);
                    best=best.min(direct_cost(&xs,&ws,&edges));
                }
                let q=fit(&xs,&ws,k).unwrap();
                let edges=std::iter::once(0).chain(q.spans.iter().map(|s|s.1)).collect::<Vec<_>>();
                let nearest=xs.iter().zip(ws).map(|(&x,w)|
                    q.levels.iter().map(|a|(x as f64-a).powi(2)).fold(f64::INFINITY,f64::min)*w as f64
                ).sum::<f64>()/ws.iter().sum::<i64>() as f64;
                assert!((q.mse-best).abs()<1e-11 && (q.mse-nearest).abs()<1e-11);
                assert!((q.mse-direct_cost(&xs,&ws,&edges)).abs()<1e-11);
            }
        }
    }

    #[test]
    fn boundaries() {
        assert_eq!(fit(&[-1,1],&[1,1],1).unwrap().mse,1.0);
        assert_eq!(fit(&[-1,1],&[1,1],2).unwrap().mse,0.0);
        assert!(fit(&[1,1],&[1,1],2).is_err());
        assert!(fit(&[1],&[0],1).is_err());
        assert!(fit(&[1],&[1],2).is_err());
    }
}
