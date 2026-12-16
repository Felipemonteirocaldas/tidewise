//! Dense linear least squares by Householder QR.

#[derive(Debug, PartialEq, Eq)]
pub enum LinAlgError {
    /// The system has fewer rows than columns, or the buffers do not match the stated shape.
    BadShape,
    /// Two or more columns are (numerically) linearly dependent.
    RankDeficient,
}

impl std::fmt::Display for LinAlgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LinAlgError::BadShape => write!(f, "inconsistent system shape"),
            LinAlgError::RankDeficient => write!(f, "design matrix is rank deficient"),
        }
    }
}

/// Solves `min ||A x - b||` for a row-major `m x n` matrix with `m >= n`.
pub fn least_squares(mut a: Vec<f64>, m: usize, n: usize, mut b: Vec<f64>) -> Result<Vec<f64>, LinAlgError> {
    if n == 0 || m < n || a.len() != m * n || b.len() != m {
        return Err(LinAlgError::BadShape);
    }
    for k in 0..n {
        let norm = (k..m).map(|i| a[i * n + k].powi(2)).sum::<f64>().sqrt();
        if norm == 0.0 {
            return Err(LinAlgError::RankDeficient);
        }
        // Householder vector v = x + sign(x0) * |x| * e1 (sign chosen to avoid cancellation).
        let alpha = if a[k * n + k] > 0.0 { -norm } else { norm };
        let mut v: Vec<f64> = (k..m).map(|i| a[i * n + k]).collect();
        v[0] -= alpha;
        let v_norm2: f64 = v.iter().map(|x| x * x).sum();
        if v_norm2 == 0.0 {
            continue;
        }
        for j in k..n {
            let dot: f64 = (k..m).map(|i| v[i - k] * a[i * n + j]).sum();
            let f = 2.0 * dot / v_norm2;
            for i in k..m {
                a[i * n + j] -= f * v[i - k];
            }
        }
        let dot: f64 = (k..m).map(|i| v[i - k] * b[i]).sum();
        let f = 2.0 * dot / v_norm2;
        for i in k..m {
            b[i] -= f * v[i - k];
        }
    }

    let diag: Vec<f64> = (0..n).map(|k| a[k * n + k].abs()).collect();
    let largest = diag.iter().cloned().fold(0.0, f64::max);
    let smallest = diag.iter().cloned().fold(f64::INFINITY, f64::min);
    if largest == 0.0 || smallest / largest < 1e-10 {
        return Err(LinAlgError::RankDeficient);
    }

    let mut x = vec![0.0; n];
    for k in (0..n).rev() {
        let tail: f64 = (k + 1..n).map(|j| a[k * n + j] * x[j]).sum();
        x[k] = (b[k] - tail) / a[k * n + k];
    }
    Ok(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_line_is_recovered() {
        // y = 2 + 3x sampled at x = 0..4
        let xs = [0.0, 1.0, 2.0, 3.0, 4.0];
        let a: Vec<f64> = xs.iter().flat_map(|&x| [1.0, x]).collect();
        let b: Vec<f64> = xs.iter().map(|&x| 2.0 + 3.0 * x).collect();
        let sol = least_squares(a, 5, 2, b).unwrap();
        assert!((sol[0] - 2.0).abs() < 1e-12 && (sol[1] - 3.0).abs() < 1e-12);
    }

    #[test]
    fn overdetermined_system_minimises_residual() {
        // Points (0,1), (1,2), (2,2): the least-squares line is y = 7/6 + x/2 (worked out by hand).
        let a = vec![1.0, 0.0, 1.0, 1.0, 1.0, 2.0];
        let b = vec![1.0, 2.0, 2.0];
        let sol = least_squares(a, 3, 2, b).unwrap();
        assert!((sol[0] - 7.0 / 6.0).abs() < 1e-12, "{sol:?}");
        assert!((sol[1] - 0.5).abs() < 1e-12, "{sol:?}");
    }

    #[test]
    fn square_system_with_pivoting_needs() {
        // First pivot is tiny; a naive elimination would lose precision.
        let a = vec![1e-12, 1.0, 1.0, 1.0];
        let b = vec![1.0, 2.0];
        let sol = least_squares(a, 2, 2, b).unwrap();
        assert!((sol[0] - 1.0).abs() < 1e-9 && (sol[1] - 1.0).abs() < 1e-9, "{sol:?}");
    }

    #[test]
    fn duplicate_columns_are_rejected() {
        let a = vec![1.0, 1.0, 2.0, 2.0, 3.0, 3.0];
        assert_eq!(least_squares(a, 3, 2, vec![1.0, 2.0, 3.0]), Err(LinAlgError::RankDeficient));
    }

    #[test]
    fn bad_shapes_are_rejected() {
        assert_eq!(least_squares(vec![1.0, 2.0], 1, 2, vec![1.0]), Err(LinAlgError::BadShape));
        assert_eq!(least_squares(vec![1.0], 1, 1, vec![]), Err(LinAlgError::BadShape));
    }
}
