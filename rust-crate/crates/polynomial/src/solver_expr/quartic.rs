use super::*;

impl Polynomial<SymbolicExpr> {
    pub fn symbolic_roots_quartic(&self) -> Vec<SymbolicComplex> {
        if self.deg() != 4 {
            return vec![];
        }
        let a0 = self.coeffs[0].clone();
        let a1 = self.coeffs[1].clone();
        let a2 = self.coeffs[2].clone();
        let a3 = self.coeffs[3].clone();
        let a4 = self.coeffs[4].clone();

        let a = a4;
        let b = a3;
        let c = a2;
        let d = a1;
        let e = a0;

        let four = int(4);
        let eight = int(8);
        let sixteen = int(16);
        let two_fifty_six = int(256);
        let three = int(3);
        let sixty_four = int(64);

        let b2 = mul(vec![b.clone(), b.clone()]);
        let b3 = mul(vec![b2.clone(), b.clone()]);
        let b4 = mul(vec![b2.clone(), b2.clone()]);

        let a_sq = mul(vec![a.clone(), a.clone()]);
        let a_cub = mul(vec![a_sq.clone(), a.clone()]);
        let a_quad = mul(vec![a_sq.clone(), a_sq.clone()]);

        let p_num = sub(
            mul(vec![eight.clone(), a.clone(), c.clone()]),
            mul(vec![three.clone(), b2.clone()]),
        );
        let p_expr = sdiv(p_num, mul(vec![eight.clone(), a_sq.clone()])).simplify();

        let q_num = add(vec![
            b3,
            neg(mul(vec![four.clone(), a.clone(), b.clone(), c.clone()])),
            mul(vec![eight.clone(), a_sq.clone(), d.clone()]),
        ]);
        let q_expr = sdiv(q_num, mul(vec![eight.clone(), a_cub.clone()])).simplify();

        let r_num = add(vec![
            neg(mul(vec![three, b4])),
            mul(vec![two_fifty_six, a_cub.clone(), e]),
            neg(mul(vec![sixty_four, a_sq.clone(), b.clone(), d])),
            mul(vec![sixteen.clone(), a.clone(), b2.clone(), c.clone()]),
            neg(mul(vec![sixteen, a_sq.clone(), c.clone(), c.clone()])),
        ]);
        let r_expr = sdiv(r_num, mul(vec![int(256), a_quad])).simplify();

        let half_rat = rat(1, 2);
        let four_r_p = mul(vec![int(4), r_expr.clone(), p_expr.clone()]);
        let q2 = mul(vec![q_expr.clone(), q_expr.clone()]);
        let const_term = sdiv(sub(four_r_p, q2.clone()), int(8));

        let z_poly = Polynomial::new(vec![
            const_term,
            neg(r_expr.clone()),
            neg(mul(vec![p_expr.clone(), half_rat])),
            int(1),
        ]);
        let z_roots = z_poly.symbolic_roots_cubic();
        let z0_expr = z_roots[0].re.clone();

        let big_r = std_sqrt(
            add(vec![
                pow(z0_expr.clone(), int(2)),
                neg(r_expr.clone()),
                mul(vec![p_expr.clone(), z0_expr.clone()]),
            ])
            .simplify(),
        );
        let two = int(2);

        // Handling division by zero symmetrically if big_r is 0.
        // Practically, we use symbolic expressions, meaning sdiv(q_expr, big_r) won't instantly panic unless strictly zero natively.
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

        let shift_expr = sdiv(b, mul(vec![int(4), a])).simplify();

        let root1 = add(vec![
            neg(shift_expr.clone()),
            scale(
                add(vec![big_r.clone(), add(vec![big_s.clone(), big_t.clone()])]),
                1,
                2,
            ),
        ])
        .simplify();
        let root2 = add(vec![
            neg(shift_expr.clone()),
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
            neg(shift_expr.clone()),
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
            neg(shift_expr.clone()),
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
