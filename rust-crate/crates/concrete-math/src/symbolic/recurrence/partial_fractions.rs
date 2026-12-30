use super::*;

// ---- New: RF + PFE（単純極）で閉形式に変換 ----
// 生成関数 G(x) = P(x)/Q(x) を構成し、Q の全根が実数かつ単純であれば、
// 残差 A_k = P(p_k) / Q'(p_k) から a_n = Σ (-A_k/p_k) * (1/p_k)^n を構成する。
// 初期値は有理数（E::Rational）のみサポート。複素極・重極・根が求まらない場合は None。
pub(super) fn solve_homogeneous_via_rf_pfe(coeffs: &Vec<R>, initials: &Vec<E>) -> Option<E> {
    let k = coeffs.len();
    if k == 0 {
        return Some(E::int(0));
    }
    // 初期値を有理数に限定
    let mut a0: Vec<R> = Vec::with_capacity(k);
    for i in 0..k {
        a0.push(e_to_r(initials.get(i)?)?);
    }
    // 分母 Q(x) = 1 + c1 x + c2 x^2 + ... + ck x^k  （a_n + c1 a_{n-1} + ... + ck a_{n-k} = 0）
    let mut d: Vec<R> = Vec::with_capacity(k + 1);
    d.push(R::from_int(1));
    for i in 0..k {
        d.push(coeffs[i].clone());
    }
    let den = Polynomial::new(d);
    // 分子 P(x)：numeric 実装と同等。p[0]=a0, p[j] = a_j - Σ_{i=1..j} c_i a_{j-i}
    let mut p: Vec<R> = vec![R::from_int(0); k];
    if k >= 1 {
        p[0] = a0[0].clone();
        for j in 1..k {
            let mut v = a0[j].clone();
            for i in 1..=j {
                v = (v + (coeffs[i - 1].clone() * a0[j - i].clone())).simplified();
            }
            p[j] = v;
        }
    }
    let num = Polynomial::new(p);
    // Q の根（複素・象徴）を取得
    let roots = den.find_roots_symbolic();
    if roots.len() != k {
        return None;
    }
    // 単純根チェック: Q'(p) != 0
    let dprime = differentiate_poly_r(&den);
    // E 構築開始
    let n_sym = E::Symbol("n".into());
    let mut terms: Vec<E> = Vec::new();
    for r in roots.iter() {
        // 実根のみ（im=0）対応
        if !r.im.clone().simplify().is_zero() {
            return None;
        }
        // 残差 A = P(r) / Q'(r)
        let pr = eval_poly_at_complex(&num, r);
        let dpr = eval_poly_at_complex(&dprime, r);
        if dpr.re.clone().simplify().is_zero() && dpr.im.clone().simplify().is_zero() {
            return None;
        }
        let a_res = pr / dpr; // Complex
                              // C = -A / p, base = 1/p
        let p_e = r.re.clone().simplify();
        if p_e.clone().is_zero() {
            return None;
        }
        // a_res は実になるはず（実係数、多項式、実根）
        let c_coeff =
            (E::mul(vec![E::int(-1), a_res.re.clone().simplify()]) / p_e.clone()).simplify();
        let base = (E::int(1) / p_e).simplify();
        let term = (c_coeff * E::pow(base, n_sym.clone())).simplify();
        terms.push(term);
    }
    if terms.is_empty() {
        return None;
    }
    Some(E::add(terms).simplify())
}

fn e_to_r(e: &E) -> Option<R> {
    if let E::Rational(r) = e {
        Some(r.clone())
    } else {
        None
    }
}

// 多項式を象徴複素数点で評価
fn eval_poly_at_complex(p: &Polynomial<R>, z: &C) -> C {
    let mut acc = C::zero();
    for coeff in p.coeffs.iter().rev() {
        acc = acc.mul(z);
        let c = E::rational(coeff.numer(), coeff.denom() as i64);
        acc = acc.add(&C::from_real(c));
    }
    acc
}

fn differentiate_poly_r(p: &Polynomial<R>) -> Polynomial<R> {
    let deg = p.deg();
    if deg <= 0 {
        return Polynomial::zero();
    }
    let mut new_coeffs: Vec<R> = Vec::with_capacity(deg as usize);
    for (i, coeff) in p.coeffs.iter().enumerate().skip(1) {
        let k = R::from_int(i as i64);
        new_coeffs.push((coeff.clone() * k).simplified());
    }
    Polynomial::new(new_coeffs)
}
