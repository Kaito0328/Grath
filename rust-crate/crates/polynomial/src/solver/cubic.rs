use super::*;

impl Polynomial<Rational> {
    pub fn symbolic_roots_cubic(&self) -> Vec<SymbolicComplex> {
        if self.deg() != 3 {
            return vec![];
        }
        let a0 = self.coeffs[0];
        let b1 = self.coeffs[1];
        let c2 = self.coeffs[2];
        let d3 = self.coeffs[3];

        let a = d3;
        let b = c2;
        let c = b1;
        let d = a0;

        let three = Rational::from_int(3);
        let eight = Rational::from_int(8);
        let nine = Rational::from_int(9);
        let twenty7 = Rational::from_int(27);
        let two = Rational::from_int(2);

        let a2 = a * a;
        let a3 = a2 * a;
        let b2 = b * b;
        let b3 = b2 * b;

        let p_rat = (three * a * c - b2) / (three * a2);
        let q_rat = (twenty7 * a2 * d - nine * a * b * c + two * b3) / (twenty7 * a3);

        let shift_rat = b / (three * a);

        let p_expr = SymbolicExpr::rational(p_rat.numer(), p_rat.denom() as i64);
        let q_expr = SymbolicExpr::rational(q_rat.numer(), q_rat.denom() as i64);
        let half = rat(1, 2);
        let q_half = mul(vec![q_expr.clone(), half.clone()]);

        let p_third = mul(vec![p_expr.clone(), rat(1, 3)]);
        let discriminant = add(vec![
            pow(q_half.clone(), int(2)),
            pow(p_third.clone(), int(3)),
        ])
        .simplify();
        let sqrt_disc = std_sqrt(discriminant.clone());

        let u = cbrt(add(vec![neg(q_half.clone()), sqrt_disc.clone()]));
        let v = cbrt(add(vec![neg(q_half.clone()), neg(sqrt_disc.clone())]));
        let y1 = add(vec![u.clone(), v.clone()]).simplify();

        let re_omega = rat(-1, 2);
        let im_omega = mul(vec![rat(1, 2), std_sqrt(int(3))]).simplify();
        let omega = SymbolicComplex {
            re: re_omega.clone(),
            im: im_omega.clone(),
        };
        let omega2 = SymbolicComplex {
            re: re_omega.clone(),
            im: neg(im_omega.clone()).simplify(),
        };

        let u_c = SymbolicComplex::from_real(u.clone());
        let v_c = SymbolicComplex::from_real(v.clone());

        let y2_c = omega.clone() * u_c.clone() + omega2.clone() * v_c.clone();
        let y3_c = omega2.clone() * u_c.clone() + omega.clone() * v_c.clone();

        let shift_expr = SymbolicExpr::rational(shift_rat.numer(), shift_rat.denom() as i64);

        let root1 = sub(y1, shift_expr.clone()).simplify();
        let root2 = SymbolicComplex {
            re: sub(y2_c.re.clone(), shift_expr.clone()).simplify(),
            im: y2_c.im.clone().simplify(),
        };
        let root3 = SymbolicComplex {
            re: sub(y3_c.re.clone(), shift_expr.clone()).simplify(),
            im: y3_c.im.clone().simplify(),
        };

        vec![SymbolicComplex::from_real(root1), root2, root3]
    }
}
