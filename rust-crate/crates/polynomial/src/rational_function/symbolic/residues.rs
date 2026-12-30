use super::*;

pub(super) fn pfe_via_simple_residues(
    num: &Polynomial<R>,
    den: &Polynomial<R>,
    poly_part: &Polynomial<R>,
) -> Option<E> {
    if den.deg() <= 0 {
        return Some(poly_part.eval_expr(E::Symbol("x".into())));
    }
    // 全根（単純）を求め、A_k = N(r_k)/D'(r_k) を計算
    let roots = den.find_roots_symbolic();
    if roots.is_empty() {
        return None;
    }
    let dprime = differentiate_poly(den);
    let x = E::Symbol("x".into());
    let mut terms: Vec<E> = vec![poly_part.eval_expr(x.clone())];
    let mut used = vec![false; roots.len()];

    for i in 0..roots.len() {
        if used[i] {
            continue;
        }
        let r = &roots[i];
        let r_is_real = r.im.clone().simplify().is_zero();
        // residue A = N(r)/D'(r)
        let n_r = eval_poly_at_complex(num, r);
        let d_r = eval_poly_at_complex(&dprime, r);
        // guard: simple root => d_r != 0（ゼロなら単純根でない）
        if d_r.re.clone().simplify().is_zero() && d_r.im.clone().simplify().is_zero() {
            return None;
        }
        let a = n_r / d_r; // SymbolicComplex の除算（実装済）

        if r_is_real {
            // 実根: A は実になるはず。安全側で実部のみ使用。
            let a_re = a.re.clone().simplify();
            let base = (x.clone() + E::mul(vec![E::int(-1), r.re.clone()]).simplify()).simplify();
            let term = (a_re * E::pow(base, E::int(-1))).simplify();
            terms.push(term);
            used[i] = true;
        } else {
            // 共役ペアを探してまとめて実数形 (β x + γ)/Q(x) にする
            let mut paired = None;
            for j in (i + 1)..roots.len() {
                if used[j] {
                    continue;
                }
                let r2 = &roots[j];
                // re 同一かつ im が符号反転ならペア
                if r.re == r2.re && r.im == (-r2.im.clone()).simplify() {
                    paired = Some(j);
                    break;
                }
            }
            let j = paired?; // 見つからなければ失敗
            used[i] = true;
            used[j] = true;
            let a_re = a.re.clone().simplify();
            let two = E::int(2);
            let beta = (two.clone() * a_re).simplify(); // β = 2 Re(A)
            let ar_conj = a.mul(&conj(r));
            let gamma = (E::mul(vec![E::int(-2), ar_conj.re.clone().simplify()])).simplify(); // γ = -2 Re(A r̄)
                                                                                              // Q(x) = (x - a)^2 + b^2
            let a_rex = r.re.clone().simplify();
            let b_imx = r.im.clone().simplify();
            let base = (x.clone() + E::mul(vec![E::int(-1), a_rex.clone()]).simplify()).simplify();
            let q_expr =
                (E::pow(base, E::int(2)) + (b_imx.clone() * b_imx.clone()).simplify()).simplify();
            let nume = (beta * x.clone() + gamma).simplify();
            let term = (nume * E::pow(q_expr, E::int(-1))).simplify();
            terms.push(term);
        }
    }
    Some(E::add(terms).simplify())
}
