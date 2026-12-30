use super::*;

impl<F: Field + Clone + PartialEq + Zero> Debug for GFExt<F> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.coeffs)
    }
}
impl<F: Field + Clone + PartialEq + Zero + One + Display> Display for GFExt<F> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        // 多項式表示: c0 + c1*x + c2*x^2 + ...（係数0は省略、係数1は x のみ）
        let mut terms: Vec<String> = Vec::new();
        for (i, c) in self.coeffs.iter().enumerate() {
            if c.is_zero() {
                continue;
            }
            let term = if i == 0 {
                format!("{c}")
            } else if *c == F::one() {
                if i == 1 {
                    "x".to_string()
                } else {
                    format!("x^{i}")
                }
            } else if i == 1 {
                format!("{c}*x")
            } else {
                format!("{c}*x^{i}")
            };
            terms.push(term);
        }
        if terms.is_empty() {
            write!(f, "0")
        } else {
            write!(f, "{}", terms.join(" + "))
        }
    }
}

// ---------------- 表示ラッパ: 生成元記号を任意化し、上付き指数も選択可 ----------------

fn to_superscript(n: isize) -> String {
    // Unicode 上付き数字への簡易変換（負号対応）
    let digits = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let minus = '⁻';
    let mut x = n;
    if x == 0 {
        return digits[0].to_string();
    }
    let mut out = String::new();
    if x < 0 {
        out.push(minus);
        x = -x;
    }
    let mut buf = Vec::new();
    while x > 0 {
        buf.push((x % 10) as usize);
        x /= 10;
    }
    for d in buf.iter().rev() {
        out.push(digits[*d]);
    }
    out
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GFExtStyle {
    pub unicode_superscript: bool,
}

pub struct GFExtDisplay<'a, F: Field + Clone + PartialEq + Zero + One + Display> {
    pub elem: &'a GFExt<F>,
    pub var: &'static str,
    pub style: GFExtStyle,
}

impl<'a, F> GFExtDisplay<'a, F>
where
    F: Field + Clone + PartialEq + Zero + One + Display,
{
    pub fn new(elem: &'a GFExt<F>, var: &'static str) -> Self {
        Self {
            elem,
            var,
            style: GFExtStyle::default(),
        }
    }
    pub fn unicode_superscript(mut self, on: bool) -> Self {
        self.style.unicode_superscript = on;
        self
    }
}

impl<'a, F> Display for GFExtDisplay<'a, F>
where
    F: Field + Clone + PartialEq + Zero + One + Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut terms: Vec<String> = Vec::new();
        for (i, c) in self.elem.coeffs.iter().enumerate() {
            if c.is_zero() {
                continue;
            }
            let i_isize = i as isize;
            let pow_str = if i == 1 {
                self.var.to_string()
            } else if i >= 2 {
                if self.style.unicode_superscript {
                    format!("{}{}", self.var, to_superscript(i_isize))
                } else {
                    format!("{}^{}", self.var, i)
                }
            } else {
                String::new()
            };

            let term = if i == 0 {
                format!("{c}")
            } else if *c == F::one() {
                pow_str
            } else if pow_str.is_empty() {
                format!("{c}")
            } else {
                format!("{c}*{pow_str}")
            };
            terms.push(term);
        }
        if terms.is_empty() {
            write!(f, "0")
        } else {
            write!(f, "{}", terms.join(" + "))
        }
    }
}

impl<F> GFExt<F>
where
    F: Field + Clone + PartialEq + Zero + One + Display,
{
    /// 既定の表示ラッパ（既定記号は "x"）
    pub fn display(&self) -> GFExtDisplay<'_, F> {
        GFExtDisplay::new(self, "x")
    }
    /// 記号を指定する表示ラッパ（例: "α"）
    pub fn display_with(&self, var: &'static str) -> GFExtDisplay<'_, F> {
        GFExtDisplay::new(self, var)
    }
}

// Vector/Matrix の Display を活かすための表示要素トレイト実装
impl<F> linalg::matrix::DisplayElement for GFExt<F>
where
    F: Field + Clone + PartialEq + Zero + Display,
{
    fn to_formatted_string(&self) -> String {
        self.to_string()
    }
}
