use std::cmp::Ordering;

use crate::prelude::*;
use algebraic::traits::{Field, Ring};
use num_complex::Complex;
use num_traits::Zero;

#[derive(Clone, Copy, Debug)]
pub enum RootMethod {
    JenkinsTraub,
    JenkinsTraubPure,
    JenkinsTraubHybrid,
    DurandKerner,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Root {
    pub value: Complex<f64>,
    pub multiplicity: usize,
}

impl Polynomial<f64> {
    pub fn to_complex(&self) -> Polynomial<Complex<f64>> {
        let complex_coeffs = self.coeffs.iter().map(|&c| Complex::new(c, 0.0)).collect();

        Polynomial::new(complex_coeffs)
    }

    pub fn find_roots(&self) -> Vec<Complex<f64>> {
        self.find_roots_with(RootMethod::JenkinsTraubHybrid)
    }

    pub fn find_roots_with(&self, method: RootMethod) -> Vec<Complex<f64>> {
        let deg = self.deg();
        if deg <= 4 && deg > 0 {
            let pc = self.to_complex();
            return match deg {
                1 => Self::find_roots_deg_1(pc.coeffs),
                2 => Self::find_roots_deg_2(pc.coeffs),
                3 => Self::find_roots_deg_3(pc.coeffs),
                4 => Self::find_roots_deg_4(pc.coeffs),
                _ => unreachable!(),
            };
        }
        match method {
            RootMethod::JenkinsTraub => Self::find_roots_jenkins_traub_hybrid(self),
            RootMethod::JenkinsTraubHybrid => Self::find_roots_jenkins_traub_hybrid(self),
            RootMethod::JenkinsTraubPure => Self::find_roots_jenkins_traub_pure(self),
            RootMethod::DurandKerner => Self::find_roots_durand_kerner(self),
        }
    }

    pub fn group_roots(roots: &[Complex<f64>], tolerance: f64) -> Vec<Root> {
        if roots.is_empty() {
            return vec![];
        }

        let mut sorted_roots = roots.to_vec();
        sorted_roots.sort_by(|a, b| match a.re.partial_cmp(&b.re) {
            Some(Ordering::Equal) => a.im.partial_cmp(&b.im).unwrap_or(Ordering::Equal),
            Some(ord) => ord,
            None => Ordering::Equal,
        });

        let mut grouped: Vec<Root> = Vec::new();
        for root in sorted_roots {
            if let Some(last) = grouped.last_mut() {
                if (last.value - root).norm() < tolerance {
                    let total_weight = last.multiplicity as f64 + 1.0;
                    last.value = (last.value * (last.multiplicity as f64) + root) / total_weight;
                    last.multiplicity += 1;
                    continue;
                }
            }

            grouped.push(Root {
                value: root,
                multiplicity: 1,
            });
        }
        grouped
    }

    fn find_roots_durand_kerner(p: &Self) -> Vec<Complex<f64>> {
        let n = p.deg();
        if n <= 0 {
            return Vec::new();
        }
        let mut pc = p.to_complex();
        let lc = pc.coeffs.last().cloned().unwrap_or_else(Complex::zero);
        if lc != Complex::new(1.0, 0.0) && lc != Complex::new(0.0, 0.0) {
            pc = &pc / &Polynomial::new(vec![lc]);
        }

        let n_usize = n as usize;
        let radius = 0.8f64;
        let mut roots: Vec<Complex<f64>> = (0..n_usize)
            .map(|k| {
                let theta = 2.0 * std::f64::consts::PI * (k as f64) / (n as f64);
                Complex::new(radius * theta.cos(), radius * theta.sin())
            })
            .collect();

        let max_iter = 256;
        let tol = 1e-12;
        for _ in 0..max_iter {
            let mut max_delta = 0.0;
            for i in 0..n_usize {
                let xi = roots[i];
                let fx = pc.eval(xi);
                let mut denom = Complex::new(1.0, 0.0);
                for (j, &xj) in roots.iter().enumerate() {
                    if i != j {
                        denom *= xi - xj;
                    }
                }
                if denom == Complex::new(0.0, 0.0) {
                    denom = Complex::new(1e-12, 0.0);
                }
                let delta = fx / denom;
                roots[i] -= delta;
                let d = delta.norm();
                if d > max_delta {
                    max_delta = d;
                }
            }
            if max_delta < tol {
                break;
            }
        }
        roots
    }
}

fn cubic_root(z: Complex<f64>) -> Complex<f64> {
    if z == Complex::new(0.0, 0.0) {
        return z;
    }
    let r = z.norm();
    let theta = z.arg();
    let root_r = r.powf(1.0 / 3.0);
    let root_theta = theta / 3.0;
    Complex::from_polar(root_r, root_theta)
}

mod closed_form;
mod jenkins_traub;
