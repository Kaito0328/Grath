use super::*;

// ---- Display ----
impl fmt::Display for ContinuousStateSpace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ContinuousStateSpace A:{}x{}, B:{}x{}, C:{}x{}, D:{}x{}",
            self.a.rows,
            self.a.cols,
            self.b.rows,
            self.b.cols,
            self.c.rows,
            self.c.cols,
            self.d.rows,
            self.d.cols
        )
    }
}

impl fmt::Display for DiscreteStateSpace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "DiscreteStateSpace A:{}x{}, B:{}x{}, C:{}x{}, D:{}x{}",
            self.a.rows,
            self.a.cols,
            self.b.rows,
            self.b.cols,
            self.c.rows,
            self.c.cols,
            self.d.rows,
            self.d.cols
        )
    }
}
