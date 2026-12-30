use super::*;

impl SymbolicComplex {
    pub fn from_latex(latex: &str) -> Result<Self> {
        let text = crate::latex::latex_to_infix(latex);
        text.parse::<SymbolicComplex>()
    }

    pub fn to_latex(&self) -> String {
        let re = self.re.clone().simplify();
        let im = self.im.clone().simplify();

        let re_is_zero = re.is_zero();
        let im_is_zero = im.is_zero();

        if re_is_zero && im_is_zero {
            return "0".to_string();
        }

        if im_is_zero {
            return re.to_latex();
        }

        if re_is_zero {
            return Self::format_imag_part_latex(&im);
        }

        let re_latex = re.to_latex();
        let im_latex = im.to_latex();

        if let Some(im_abs_latex) = im_latex.strip_prefix('-') {
            // 虚部が負の場合: a - bi
            let op = "-";
            if im.clone().neg() == SymbolicExpr::int(1) {
                // -im == 1, つまり im == -1
                format!("{}{}{}", re_latex, op, "i")
            } else {
                let im_part = match im.neg() {
                    // -im (絶対値)に対して括弧を判断
                    SymbolicExpr::Add(_) => format!("({})", im_abs_latex),
                    _ => im_abs_latex.to_string(),
                };
                format!("{}{}{}i", re_latex, op, im_part)
            }
        } else {
            // 虚部が正の場合: a + bi
            let op = "+";
            if im == SymbolicExpr::int(1) {
                format!("{}{}{}", re_latex, op, "i")
            } else {
                let im_part = match im {
                    SymbolicExpr::Add(_) => format!("({})", im_latex),
                    _ => im_latex,
                };
                format!("{}{}{}i", re_latex, op, im_part)
            }
        }
    }

    fn format_imag_part_latex(im: &SymbolicExpr) -> String {
        if *im == SymbolicExpr::int(1) {
            return "i".to_string();
        }
        if *im == SymbolicExpr::int(-1) {
            return "-i".to_string();
        }

        match im {
            SymbolicExpr::Add(_) => format!("({})i", im.to_latex()),
            _ => format!("{}i", im.to_latex()),
        }
    }
}

impl FromStr for SymbolicComplex {
    type Err = AlgebraicError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        // ステップ1で改造したパーサーを使って、まず SymbolicExpr に変換する
        let expr = s.parse::<SymbolicExpr>()?;

        // パース結果の式を解析して、実部と虚部に分離する
        let (re, im) = separate_real_imag(expr);

        // 分離した結果を元に SymbolicComplex を組み立てる
        Ok(SymbolicComplex::new(re, im))
    }
}

/// SymbolicExpr を実部と虚部に分離するヘルパー関数 (ここが"大工さん"の頭脳！)
fn separate_real_imag(expr: SymbolicExpr) -> (SymbolicExpr, SymbolicExpr) {
    let i = SymbolicExpr::Symbol("i".to_string());

    match expr {
        // 足し算の場合: 各項を再帰的に分離し、結果を合算する
        SymbolicExpr::Add(terms) => {
            let mut re_terms = vec![];
            let mut im_terms = vec![];
            for term in terms {
                let (re_part, im_part) = separate_real_imag(term);
                if !re_part.is_zero() {
                    re_terms.push(re_part);
                }
                if !im_part.is_zero() {
                    im_terms.push(im_part);
                }
            }
            (SymbolicExpr::add(re_terms), SymbolicExpr::add(im_terms))
        }
        // 掛け算の場合: 'i' が含まれているかチェック
        SymbolicExpr::Mul(mut factors) => {
            if let Some(pos) = factors.iter().position(|f| *f == i) {
                // 'i' が見つかったら、それを取り除く
                factors.remove(pos);
                // 残りの積が虚部の係数になる (実部はこの項からは生まれない)
                let im_coeff = SymbolicExpr::mul(factors);
                (SymbolicExpr::int(0), im_coeff)
            } else {
                // 'i' がなければ、この項全体が実部
                (SymbolicExpr::Mul(factors), SymbolicExpr::int(0))
            }
        }
        // 式が 'i' そのものだった場合
        e if e == i => (SymbolicExpr::int(0), SymbolicExpr::int(1)),

        // それ以外の全ての式 (数値、べき乗、'i'以外のシンボルなど) は実部とみなす
        e => (e, SymbolicExpr::int(0)),
    }
}
