use super::*;

// GF(2) 向けシンドローム復号（有界距離復号: 重み <= t の誤りを補正）。見つからなければ None。
pub fn compute_syndrome_gf2(h: &ParityCheckMatrix<GFp<2>>, r: &Codeword<GFp<2>>) -> Syndrome {
    let n = h.0.cols;
    let m = h.0.rows;
    let v = r.as_ref();
    assert_eq!(v.dim(), n);
    let mut out = vec![GFp::<2>(0); m];
    for (i, out_i) in out.iter_mut().enumerate().take(m) {
        let mut acc = GFp::<2>(0);
        for j in 0..n {
            let prod = h.0[(i, j)] * v[j];
            acc = acc + prod;
        }
        *out_i = acc;
    }
    Syndrome(Vector::new(out))
}

pub fn syndrome_decode_gf2(
    h: &ParityCheckMatrix<GFp<2>>,
    r: &Codeword<GFp<2>>,
    t: usize,
) -> CodingResult<Codeword<GFp<2>>> {
    let n = h.0.cols;
    let v = r.as_ref();
    assert_eq!(v.dim(), n);
    let syn = compute_syndrome_gf2(h, r);
    let zero_syn = syn.0.iter().all(|x| x.0 == 0);
    if zero_syn {
        return Ok(r.clone());
    }

    // 症候表: syndrome -> エラーベクトル（最小重み）
    let mut table: HashMap<Vec<u16>, Vector<GFp<2>>> = HashMap::new();
    // 重み 1..=t を列挙
    fn enumerate_errors(
        n: usize,
        start: usize,
        left: usize,
        cur: &mut Vec<usize>,
        out: &mut Vec<Vec<usize>>,
    ) {
        if left == 0 {
            out.push(cur.clone());
            return;
        }
        for pos in start..=n - left {
            cur.push(pos);
            enumerate_errors(n, pos + 1, left - 1, cur, out);
            cur.pop();
        }
    }
    for w in 1..=t {
        let mut combs = Vec::new();
        enumerate_errors(n, 0, w, &mut Vec::new(), &mut combs);
        for idxs in combs {
            let mut e = vec![GFp::<2>(0); n];
            for &j in &idxs {
                e[j] = GFp::<2>(1);
            }
            let ev = Vector::new(e);
            // syn = H * e^T
            let mrows = h.0.rows;
            let mut syn = vec![GFp::<2>(0); mrows];
            for (i, syn_i) in syn.iter_mut().enumerate().take(mrows) {
                let mut acc = GFp::<2>(0);
                for j in 0..n {
                    let prod = h.0[(i, j)] * ev[j];
                    acc = acc + prod;
                }
                *syn_i = acc;
            }
            let key: Vec<u16> = syn.iter().map(|x| x.0).collect();
            table.entry(key).or_insert(ev);
        }
    }
    let key: Vec<u16> = syn.0.iter().map(|x| x.0).collect();
    if let Some(e) = table.get(&key) {
        let corrected = v.clone() + e.clone();
        return Ok(Codeword::from(corrected));
    }
    Err(CodingError::DecodeFailure {
        text: "No error pattern within t found for given syndrome".into(),
    })
}

pub fn bounded_distance_decode_gf2(
    h: &ParityCheckMatrix<GFp<2>>,
    r: &Codeword<GFp<2>>,
    t: usize,
) -> CodingResult<Codeword<GFp<2>>> {
    syndrome_decode_gf2(h, r, t)
}
