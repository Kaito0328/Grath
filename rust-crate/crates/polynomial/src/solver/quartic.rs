use super::*;

impl Polynomial<Rational> {
    pub fn symbolic_roots_quartic(&self) -> Vec<SymbolicComplex> {
        if self.deg() != 4 {
            return vec![];
        }
        let a0 = self.coeffs[0];
        let a1 = self.coeffs[1];
        let a2 = self.coeffs[2];
        let a3 = self.coeffs[3];
        let a4 = self.coeffs[4];

        let a = a4;
        let b = a3;
        let c = a2;
        let d = a1;
        let e = a0;

        let four = Rational::from_int(4);
        let eight = Rational::from_int(8);
        let sixteen = Rational::from_int(16);
        let two_fifty_six = Rational::from_int(256);
        let three = Rational::from_int(3);
        let sixty_four = Rational::from_int(64);

        let b2 = b * b;
        let b3 = b2 * b;
        let b4 = b2 * b2;

        let p_rat = (eight * a * c - three * b2) / (eight * a * a);
        let q_rat = (b3 - four * a * b * c + eight * a * a * d) / (eight * a * a * a);
        let r_rat = (-three * b4 + two_fifty_six * a * a * a * e - sixty_four * a * a * b * d
            + sixteen * a * b2 * c
            - sixteen * a * a * c * c)
            / (two_fifty_six * a * a * a * a);

        let p_expr = SymbolicExpr::rational(p_rat.numer(), p_rat.denom() as i64);
        let q_expr = SymbolicExpr::rational(q_rat.numer(), q_rat.denom() as i64);
        let r_expr = SymbolicExpr::rational(r_rat.numer(), r_rat.denom() as i64);

        if q_rat.numer() == 0 {
            let disc = (p_rat * p_rat) - Rational::from_int(4) * r_rat;
            let disc_expr = SymbolicExpr::rational(disc.numer(), disc.denom() as i64);
            let sqrt_disc = std_sqrt(disc_expr);
            let two = int(2);
            let p_e = p_expr.clone();
            let z1 = sdiv(add(vec![neg(p_e.clone()), sqrt_disc.clone()]), two.clone()).simplify();
            let z2 = sdiv(
                add(vec![neg(p_e.clone()), neg(sqrt_disc.clone())]),
                two.clone(),
            )
            .simplify();
            let y_candidates = vec![
                std_sqrt(z1.clone()),
                neg(std_sqrt(z1)),
                std_sqrt(z2.clone()),
                neg(std_sqrt(z2)),
            ];
            let shift_val = b / (four * a);
            let shift = SymbolicExpr::rational(shift_val.numer(), shift_val.denom() as i64);
            return y_candidates
                .into_iter()
                .map(|y| SymbolicComplex::from_real(sub(y, shift.clone()).simplify()))
                .collect();
        }

        let half_rat = Rational::try_new(1, 2).unwrap();
        let four_r_p = Rational::from_int(4) * r_rat * p_rat;
        let q2 = q_rat * q_rat;
        let const_term = (four_r_p - q2) / (Rational::from_int(8));

        let z_poly = Polynomial::new(vec![
            const_term,
            -r_rat,
            -(p_rat * half_rat),
            Rational::from_int(1),
        ]);
        let z_roots = z_poly.symbolic_roots_cubic();
        let z0 = &z_roots[0];
        let z0_expr = z0.re.clone();

        let big_r = std_sqrt(
            add(vec![
                pow(z0_expr.clone(), int(2)),
                neg(r_expr.clone()),
                mul(vec![p_expr.clone(), z0_expr.clone()]),
            ])
            .simplify(),
        );
        let two = int(2);
        let big_s = std_sqrt(
            sdiv(
                add(vec![
                    mul(vec![int(2), z0_expr.clone()]),
                    neg(p_expr.clone()),
                    neg(sdiv(q_expr.clone(), big_r.clone())),
                ]),
                two.clone(),
            )
            .simplify(),
        );
        let big_t = std_sqrt(
            sdiv(
                add(vec![
                    mul(vec![int(2), z0_expr.clone()]),
                    neg(p_expr.clone()),
                    sdiv(q_expr.clone(), big_r.clone()),
                ]),
                two.clone(),
            )
            .simplify(),
        );

        let shift_val = b / (Rational::from_int(4) * a);
        let shift = SymbolicExpr::rational(shift_val.numer(), shift_val.denom() as i64);

        let root1 = add(vec![
            neg(shift.clone()),
            scale(
                add(vec![big_r.clone(), add(vec![big_s.clone(), big_t.clone()])]),
                1,
                2,
            ),
        ])
        .simplify();
        let root2 = add(vec![
            neg(shift.clone()),
            scale(
                add(vec![
                    big_r.clone(),
                    add(vec![big_s.clone(), neg(big_t.clone())]),
                ]),
                1,
                2,
            ),
        ])
        .simplify();
        let root3 = add(vec![
            neg(shift.clone()),
            scale(
                add(vec![
                    neg(big_r.clone()),
                    add(vec![big_s.clone(), neg(big_t.clone())]),
                ]),
                1,
                2,
            ),
        ])
        .simplify();
        let root4 = add(vec![
            neg(shift.clone()),
            scale(
                add(vec![
                    neg(big_r.clone()),
                    add(vec![big_s.clone(), big_t.clone()]),
                ]),
                1,
                2,
            ),
        ])
        .simplify();

        vec![root1, root2, root3, root4]
            .into_iter()
            .map(|r| SymbolicComplex::from_real(r))
            .collect()
    }
}
