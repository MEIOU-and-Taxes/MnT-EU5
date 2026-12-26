use anyhow::{Result, bail};

/// Pure-Rust dense linear algebra for Jacobian inversion `(I - J_x)^{-1} J_theta`,
/// Newton-Krylov fixed-point solves, and exact nonsymmetric real-matrix eigenvalues
/// (Householder Hessenberg reduction + Francis double-shift QR iteration).

#[derive(Clone, Debug)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Matrix {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![0.0; rows * cols],
        }
    }

    pub fn identity(n: usize) -> Self {
        let mut m = Self::zeros(n, n);
        for i in 0..n {
            m[(i, i)] = 1.0;
        }
        m
    }

    #[inline]
    #[allow(dead_code)]
    pub fn get(&self, r: usize, c: usize) -> f64 {
        self.data[r * self.cols + c]
    }

    #[inline]
    #[allow(dead_code)]
    pub fn set(&mut self, r: usize, c: usize, v: f64) {
        self.data[r * self.cols + c] = v;
    }

    pub fn sub(&self, other: &Self) -> Self {
        assert_eq!(self.rows, other.rows);
        assert_eq!(self.cols, other.cols);
        Self {
            rows: self.rows,
            cols: self.cols,
            data: self
                .data
                .iter()
                .zip(other.data.iter())
                .map(|(a, b)| a - b)
                .collect(),
        }
    }

    pub fn matvec(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(self.cols, x.len());
        let mut out = vec![0.0; self.rows];
        for r in 0..self.rows {
            let mut acc = 0.0;
            let row = r * self.cols;
            for c in 0..self.cols {
                acc += self.data[row + c] * x[c];
            }
            out[r] = acc;
        }
        out
    }
}

impl std::ops::Index<(usize, usize)> for Matrix {
    type Output = f64;
    #[inline]
    fn index(&self, (r, c): (usize, usize)) -> &f64 {
        &self.data[r * self.cols + c]
    }
}

impl std::ops::IndexMut<(usize, usize)> for Matrix {
    #[inline]
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut f64 {
        &mut self.data[r * self.cols + c]
    }
}

/// Solve `A X = B` for multiple right-hand sides using Gaussian elimination with partial pivoting.
pub fn solve_multi(a_in: &Matrix, b_in: &Matrix) -> Result<Matrix> {
    let n = a_in.rows;
    if a_in.cols != n || b_in.rows != n {
        bail!("solve_multi dimension mismatch");
    }
    let m = b_in.cols;
    let mut a = a_in.clone();
    let mut b = b_in.clone();

    for k in 0..n {
        let mut piv_row = k;
        let mut piv_abs = a[(k, k)].abs();
        for i in (k + 1)..n {
            let v = a[(i, k)].abs();
            if v > piv_abs {
                piv_abs = v;
                piv_row = i;
            }
        }
        if piv_abs < 1e-13 {
            // Tikhonov micro-regularization so near-singular neutral modes stay finite
            a[(k, k)] += 1e-9;
        }
        if piv_row != k {
            for j in k..n {
                let tmp = a[(k, j)];
                a[(k, j)] = a[(piv_row, j)];
                a[(piv_row, j)] = tmp;
            }
            for j in 0..m {
                let tmp = b[(k, j)];
                b[(k, j)] = b[(piv_row, j)];
                b[(piv_row, j)] = tmp;
            }
        }
        let diag = a[(k, k)];
        for i in (k + 1)..n {
            let factor = a[(i, k)] / diag;
            a[(i, k)] = 0.0;
            for j in (k + 1)..n {
                a[(i, j)] -= factor * a[(k, j)];
            }
            for j in 0..m {
                b[(i, j)] -= factor * b[(k, j)];
            }
        }
    }

    let mut x = Matrix::zeros(n, m);
    for i in (0..n).rev() {
        let diag = a[(i, i)];
        for j in 0..m {
            let mut sum = b[(i, j)];
            for k in (i + 1)..n {
                sum -= a[(i, k)] * x[(k, j)];
            }
            x[(i, j)] = sum / diag;
        }
    }
    Ok(x)
}

#[allow(dead_code)]
pub fn solve_vec(a: &Matrix, b: &[f64]) -> Result<Vec<f64>> {
    let mut bm = Matrix::zeros(b.len(), 1);
    for (i, &v) in b.iter().enumerate() {
        bm[(i, 0)] = v;
    }
    let xm = solve_multi(a, &bm)?;
    Ok((0..b.len()).map(|i| xm[(i, 0)]).collect())
}

#[derive(Clone, Copy, Debug)]
pub struct Complex64 {
    pub re: f64,
    pub im: f64,
}

impl Complex64 {
    #[inline]
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// Oscillation period in ticks if this eigenvalue has nonzero imaginary part.
    pub fn period_months(self) -> Option<f64> {
        if self.im.abs() < 1e-6 {
            return None;
        }
        let theta = self.im.atan2(self.re).abs();
        if theta > 1e-6 {
            Some(2.0 * std::f64::consts::PI / theta)
        } else {
            None
        }
    }
}

/// Reduce real `n x n` matrix to upper Hessenberg form via Householder reflections.
fn hessenberg(a: &Matrix) -> Matrix {
    let n = a.rows;
    let mut h = a.clone();
    if n <= 2 {
        return h;
    }
    for k in 0..(n - 2) {
        let m = n - k - 1;
        let mut norm2 = 0.0;
        for i in (k + 1)..n {
            norm2 += h[(i, k)] * h[(i, k)];
        }
        let norm = norm2.sqrt();
        if norm < 1e-15 {
            continue;
        }
        let alpha = if h[(k + 1, k)] >= 0.0 { -norm } else { norm };
        let mut v = vec![0.0; m];
        v[0] = h[(k + 1, k)] - alpha;
        for i in 1..m {
            v[i] = h[(k + 1 + i, k)];
        }
        let v_norm2: f64 = v.iter().map(|x| x * x).sum();
        if v_norm2 < 1e-30 {
            continue;
        }
        let beta = 2.0 / v_norm2;

        // Left multiply: H[k+1..n, k..n] -= beta * v * (v^T * H[k+1..n, k..n])
        for j in k..n {
            let mut dot = 0.0;
            for i in 0..m {
                dot += v[i] * h[(k + 1 + i, j)];
            }
            let s = beta * dot;
            for i in 0..m {
                h[(k + 1 + i, j)] -= s * v[i];
            }
        }
        // Right multiply: H[0..n, k+1..n] -= beta * (H[0..n, k+1..n] * v) * v^T
        for i in 0..n {
            let mut dot = 0.0;
            for j in 0..m {
                dot += h[(i, k + 1 + j)] * v[j];
            }
            let s = beta * dot;
            for j in 0..m {
                h[(i, k + 1 + j)] -= s * v[j];
            }
        }
        // Zero out exact sub-subdiagonal noise
        for i in (k + 2)..n {
            h[(i, k)] = 0.0;
        }
    }
    h
}

/// Compute all complex eigenvalues of a real `n x n` matrix via Francis implicit double-shift QR.
pub fn real_eigenvalues(a: &Matrix) -> Vec<Complex64> {
    let n = a.rows;
    assert_eq!(n, a.cols);
    if n == 0 {
        return vec![];
    }
    if n == 1 {
        return vec![Complex64 {
            re: a[(0, 0)],
            im: 0.0,
        }];
    }

    let mut h = hessenberg(a);
    let mut eigs = Vec::with_capacity(n);
    let eps = 1e-12;
    let mut hi = n - 1;
    let mut iter = 0usize;
    let max_iter = 60 * n;

    while hi > 0 && iter < max_iter {
        iter += 1;
        // Find smallest active subblock [lo..=hi]
        let mut lo = hi;
        while lo > 0 {
            let s = h[(lo - 1, lo - 1)].abs() + h[(lo, lo)].abs();
            let scale = if s == 0.0 { 1.0 } else { s };
            if h[(lo, lo - 1)].abs() <= eps * scale {
                h[(lo, lo - 1)] = 0.0;
                break;
            }
            lo -= 1;
        }

        if lo == hi {
            // 1x1 block converged
            eigs.push(Complex64 {
                re: h[(hi, hi)],
                im: 0.0,
            });
            hi -= 1;
            continue;
        }
        if lo + 1 == hi {
            // 2x2 block converged
            let (e1, e2) = eig_2x2(
                h[(lo, lo)],
                h[(lo, hi)],
                h[(hi, lo)],
                h[(hi, hi)],
            );
            eigs.push(e1);
            eigs.push(e2);
            if hi < 2 {
                eigs.sort_by(|a, b| b.abs().partial_cmp(&a.abs()).unwrap_or(std::cmp::Ordering::Equal));
                return eigs;
            }
            hi -= 2;
            continue;
        }

        // Francis double-shift QR step on H[lo..=hi, lo..=hi]
        let m = hi;
        let (s, t) = if iter % 15 == 0 {
            // Exceptional shift to break symmetry/cycling
            let w = h[(m, m - 1)].abs() + h[(m - 1, m - 2)].abs();
            (1.5 * w, w * w)
        } else {
            let a11 = h[(m - 1, m - 1)];
            let a12 = h[(m - 1, m)];
            let a21 = h[(m, m - 1)];
            let a22 = h[(m, m)];
            (a11 + a22, a11 * a22 - a12 * a21)
        };

        let h00 = h[(lo, lo)];
        let h01 = h[(lo, lo + 1)];
        let h10 = h[(lo + 1, lo)];
        let h11 = h[(lo + 1, lo + 1)];
        let h21 = h[(lo + 2, lo + 1)];

        let mut x = h00 * h00 + h01 * h10 - s * h00 + t;
        let mut y = h10 * (h00 + h11 - s);
        let mut z = h10 * h21;

        for k in lo..=(hi - 2) {
            let mut v = [x, y, z];
            let norm = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            if norm > 1e-30 {
                let alpha = if v[0] >= 0.0 { -norm } else { norm };
                v[0] -= alpha;
                let v2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
                if v2 > 1e-30 {
                    let beta = 2.0 / v2;
                    let col_start = if k > lo { k - 1 } else { lo };
                    for j in col_start..n {
                        let dot = v[0] * h[(k, j)] + v[1] * h[(k + 1, j)] + v[2] * h[(k + 2, j)];
                        let sc = beta * dot;
                        h[(k, j)] -= sc * v[0];
                        h[(k + 1, j)] -= sc * v[1];
                        h[(k + 2, j)] -= sc * v[2];
                    }
                    let row_end = (k + 3).min(hi);
                    for i in 0..=row_end {
                        let dot = h[(i, k)] * v[0] + h[(i, k + 1)] * v[1] + h[(i, k + 2)] * v[2];
                        let sc = beta * dot;
                        h[(i, k)] -= sc * v[0];
                        h[(i, k + 1)] -= sc * v[1];
                        h[(i, k + 2)] -= sc * v[2];
                    }
                }
            }
            if k + 2 < hi {
                x = h[(k + 1, k)];
                y = h[(k + 2, k)];
                z = if k + 3 <= hi { h[(k + 3, k)] } else { 0.0 };
            }
        }

        // Final 2x2 Householder reflector at (hi - 1, hi)
        let k = hi - 1;
        let mut v2 = [h[(k, k - 1)], h[(k + 1, k - 1)]];
        let norm = v2[0].hypot(v2[1]);
        if norm > 1e-30 {
            let alpha = if v2[0] >= 0.0 { -norm } else { norm };
            v2[0] -= alpha;
            let vn2 = v2[0] * v2[0] + v2[1] * v2[1];
            if vn2 > 1e-30 {
                let beta = 2.0 / vn2;
                for j in (k - 1)..n {
                    let dot = v2[0] * h[(k, j)] + v2[1] * h[(k + 1, j)];
                    let sc = beta * dot;
                    h[(k, j)] -= sc * v2[0];
                    h[(k + 1, j)] -= sc * v2[1];
                }
                for i in 0..=hi {
                    let dot = h[(i, k)] * v2[0] + h[(i, k + 1)] * v2[1];
                    let sc = beta * dot;
                    h[(i, k)] -= sc * v2[0];
                    h[(i, k + 1)] -= sc * v2[1];
                }
            }
        }
    }

    if hi == 0 {
        eigs.push(Complex64 {
            re: h[(0, 0)],
            im: 0.0,
        });
    } else if eigs.len() < n {
        // Fallback for any unconverged diagonal
        for i in 0..=hi {
            eigs.push(Complex64 {
                re: h[(i, i)],
                im: 0.0,
            });
        }
    }

    eigs.sort_by(|a, b| b.abs().partial_cmp(&a.abs()).unwrap_or(std::cmp::Ordering::Equal));
    eigs
}

fn eig_2x2(a: f64, b: f64, c: f64, d: f64) -> (Complex64, Complex64) {
    let tr = a + d;
    let det = a * d - b * c;
    let disc = tr * tr - 4.0 * det;
    if disc >= 0.0 {
        let s = disc.sqrt();
        (
            Complex64 {
                re: 0.5 * (tr + s),
                im: 0.0,
            },
            Complex64 {
                re: 0.5 * (tr - s),
                im: 0.0,
            },
        )
    } else {
        let s = (-disc).sqrt();
        (
            Complex64 {
                re: 0.5 * tr,
                im: 0.5 * s,
            },
            Complex64 {
                re: 0.5 * tr,
                im: -0.5 * s,
            },
        )
    }
}

/// Dominant real/modulus eigenvector approximation via power iteration on `A`.
pub fn dominant_eigenvector(a: &Matrix, steps: usize) -> Vec<f64> {
    let n = a.rows;
    let mut v = vec![1.0 / (n as f64).sqrt(); n];
    for _ in 0..steps {
        let w = a.matvec(&v);
        let norm = w.iter().map(|x| x * x).sum::<f64>().sqrt();
        if norm < 1e-15 {
            break;
        }
        for i in 0..n {
            v[i] = w[i] / norm;
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eigenvalues_sorted_when_terminating_on_2x2_block() {
        // Upper-left 2x2 block has eigenvalues ~0.99 +/- 0.02i, bottom-right 1x1 has 0.70.
        // Ensures early return on final 2x2 block still sorts eigenvalues descending by modulus.
        let mut m = Matrix::zeros(3, 3);
        m[(0, 0)] = 0.99;
        m[(0, 1)] = 0.02;
        m[(1, 0)] = -0.02;
        m[(1, 1)] = 0.99;
        m[(2, 2)] = 0.70;

        let eigs = real_eigenvalues(&m);
        assert_eq!(eigs.len(), 3);
        let expected_top = 0.99_f64.hypot(0.02);
        assert!(
            (eigs[0].abs() - expected_top).abs() < 1e-9,
            "expected largest modulus {}, got {:?}",
            expected_top,
            eigs
        );
        assert!((eigs[2].abs() - 0.70).abs() < 1e-9);
        let trace_sum: f64 = eigs.iter().map(|e| e.re).sum();
        assert!((trace_sum - (0.99 + 0.99 + 0.70)).abs() < 1e-9);
    }
}
