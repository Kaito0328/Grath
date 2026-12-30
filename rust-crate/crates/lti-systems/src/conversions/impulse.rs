use super::*;

/// インパルス不変法（Impulse Invariance / Matched-Z）: 連続TF → 離散TF（fsを保持）
/// 前提: 真にプロパー（deg(num) <= deg(den)）。定数項の多項式部分は直接項として扱います。
pub fn impulse_invariant(ctf: &CTF, fs: f64) -> DTF {
    assert!(fs > 0.0);
    let ts = 1.0 / fs;

    // 部分分数分解（複素極・重極に対応）
    let pfe = ctf.ratio.partial_fraction_expansion();

    // 多項式部分（定数項のみ許容）: c0 は直接項として B に加算するため後で使用
    let poly_part = pfe.polynomial_part;
    assert!(
        poly_part.deg() <= 0,
        "impulse_invariant requires strictly proper or at most constant polynomial part"
    );
    let c0 = poly_part.get(0);

    // 変数は r = z^{-1}。複素多項式で合成し、最後に実数化する。
    type PolyC = Polynomial<Complex<f64>>;

    // 極ごとの (1 - alpha_i r)^{m_i} を構築し、共通分母 A(r) を作る
    let mut factors: Vec<PolyC> = Vec::new();
    let mut alphas: Vec<Complex<f64>> = Vec::new();
    let mut multiplicities: Vec<usize> = Vec::new();
    for term in &pfe.pole_terms {
        let p = term.pole; // Complex<f64>
        let m = term.coefficients.len();
        let alpha = (p * Complex::new(ts, 0.0)).exp();
        // (1 - alpha r)^m = sum_{k=0..m} C(m,k) (-alpha)^k r^k
        let one = Complex::new(1.0, 0.0);
        let mut factor = PolyC::new(vec![one]);
        let lin = PolyC::new(vec![one, -alpha]); // 1 - alpha r
        for _ in 0..m {
            factor = &factor * &lin;
        }
        factors.push(factor);
        alphas.push(alpha);
        multiplicities.push(m);
    }
    // A(r) = Π_i (1 - alpha_i r)^{m_i}
    let mut a_c = PolyC::one();
    for f in &factors {
        a_c = &a_c * f;
    }

    // B(r) 複素を構築
    let mut b_c = PolyC::zero();
    for (i, term) in pfe.pole_terms.iter().enumerate() {
        let m_i = multiplicities[i];
        let alpha_i = alphas[i];

        // other = A / factor_i （積で再計算）
        let mut other = PolyC::one();
        for (j, f) in factors.iter().enumerate() {
            if j != i {
                other = &other * f;
            }
        }

        // S_k(q) を q で構築するための基底
        // S_0(q) = 1 / (1 - q), S_{k+1}(q) = q * d/dq S_k(q)
        // ここでは個々の j に対して都度生成する
        for j in 1..=m_i {
            let c_j = term.coefficients[j - 1]; // Complex residue for (s - p)^{-j}

            // S_{j-1}(q) を構築（有理関数）
            let s_num = Polynomial::one();
            let s_den = Polynomial::one()
                - Polynomial::new(vec![Complex::new(0.0, 0.0), Complex::new(1.0, 0.0)]); // 1 - q
            let mut s_rf = CRational::new(s_num.clone(), s_den.clone());
            for _k in 0..(j - 1) {
                // s_rf = q * d/dq s_rf
                let deriv = s_rf.differentiate();
                let q_poly = Polynomial::new(vec![Complex::new(0.0, 0.0), Complex::new(1.0, 0.0)]);
                s_rf = CRational::new(&deriv.numerator * &q_poly, deriv.denominator);
            }

            // 置換 q -> alpha_i * r （r = z^{-1}）
            let sub_num = poly_substitute_scale(&s_rf.numerator, alpha_i);
            let _sub_den = poly_substitute_scale(&s_rf.denominator, alpha_i);

            // スケール: T^{j-1} / (j-1)! * c_j
            let scale = c_j
                * Complex::new(
                    ts.powi((j - 1) as i32) / factorial((j - 1) as u32) as f64,
                    0.0,
                );
            let mut term_num = &sub_num * scale;

            // 共通分母 A に合わせる: × (1 - alpha_i r)^{m_i - j} × Π_{k≠i} (1 - alpha_k r)^{m_k}
            // sub_den = (1 - alpha_i r)^j になっているはず
            if m_i > j {
                let mut extra = PolyC::one();
                let lin = PolyC::new(vec![Complex::new(1.0, 0.0), -alpha_i]);
                for _ in 0..(m_i - j) {
                    extra = &extra * &lin;
                }
                term_num = &term_num * &extra;
            }
            term_num = &term_num * &other;

            // 加算
            b_c = &b_c + &term_num;
        }
    }

    // 定数多項式部分 c0 を反映（H(z) = c0 + ...）→ B += c0 * A
    if c0 != 0.0 {
        let c0c = Complex::new(c0, 0.0);
        b_c = &b_c + &(&a_c * c0c);
    }

    // 実数化（共役対のはずなので虚部は消える想定）。数値誤差を丸める。
    let b_real = poly_complex_to_real(&b_c);
    let a_real = poly_complex_to_real(&a_c);

    DTF::new_with_fs(b_real, a_real, fs)
}

// --- helpers (complex polynomial/rational utilities) ---

fn factorial(n: u32) -> u64 {
    (1..=n as u64).product::<u64>().max(1)
}

fn poly_substitute_scale(
    poly: &Polynomial<Complex<f64>>,
    alpha: Complex<f64>,
) -> Polynomial<Complex<f64>> {
    // 各係数 c_k に alpha^k を掛ける（q^k -> (alpha r)^k）
    let mut out: Vec<Complex<f64>> = Vec::with_capacity(poly.coeffs.len());
    let mut alpha_k = Complex::new(1.0, 0.0);
    for &ck in &poly.coeffs {
        out.push(ck * alpha_k);
        alpha_k *= alpha;
    }
    Polynomial::new(out)
}

fn poly_complex_to_real(pc: &Polynomial<Complex<f64>>) -> Polynomial<f64> {
    let tol = 1e-9;
    let mut out: Vec<f64> = Vec::with_capacity(pc.coeffs.len());
    for c in &pc.coeffs {
        assert!(
            c.im.abs() < tol,
            "expected real coefficients after pairing, got imag {}",
            c.im
        );
        out.push(c.re);
    }
    Polynomial::new(out)
}
