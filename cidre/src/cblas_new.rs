pub mod cblas {

    #[link(name = "Accelerate", kind = "framework")]
    unsafe extern "C-unwind" {
        #[link_name = "cblas_scopy"]
        #[doc(alias = "cblas_scopy")]
        pub fn _copy_f32(n: isize, x: *const f32, inc_x: isize, y: *mut f32, inc_y: isize);

        #[link_name = "cblas_saxpy"]
        #[doc(alias = "cblas_saxpy")]
        pub fn _axpy_f32(
            n: isize,
            alpha: f32,
            x: *const f32,
            inc_x: isize,
            y: *mut f32,
            inc_y: isize,
        );

        #[link_name = "cblas_sdot"]
        #[doc(alias = "cblas_sdot")]
        pub fn _dot_f32(n: isize, x: *const f32, inc_x: isize, y: *const f32, inc_y: isize) -> f32;

        #[link_name = "cblas_isamax"]
        #[doc(alias = "cblas_isamax")]
        pub fn _i_abs_max_f32(n: isize, x: *const f32, inc_x: isize) -> isize;

        /// `c = alpha * op(a) * op(b) + beta * c`, where `op(a)` is `m x k`, `op(b)` is `k x n`
        /// and `c` is `m x n`.
        ///
        /// The integer arguments are C `int`s: some of them are passed on the stack, so they
        /// can't be widened.
        #[link_name = "cblas_sgemm"]
        #[doc(alias = "cblas_sgemm")]
        pub fn _gemm_f32(
            order: Order,
            trans_a: Transpose,
            trans_b: Transpose,
            m: i32,
            n: i32,
            k: i32,
            alpha: f32,
            a: *const f32,
            lda: i32,
            b: *const f32,
            ldb: i32,
            beta: f32,
            c: *mut f32,
            ldc: i32,
        );
    }

    #[doc(alias = "CBLAS_ORDER")]
    #[derive(Debug, Copy, Clone, Eq, PartialEq)]
    #[repr(i32)]
    pub enum Order {
        #[doc(alias = "CblasRowMajor")]
        RowMajor = 101,
        #[doc(alias = "CblasColMajor")]
        ColMajor = 102,
    }

    #[doc(alias = "CBLAS_TRANSPOSE")]
    #[derive(Debug, Copy, Clone, Eq, PartialEq)]
    #[repr(i32)]
    pub enum Transpose {
        #[doc(alias = "CblasNoTrans")]
        No = 111,
        #[doc(alias = "CblasTrans")]
        Trans = 112,
        #[doc(alias = "CblasConjTrans")]
        ConjTrans = 113,
    }

    /// Row-major `c = alpha * op(a) * op(b) + beta * c` on slices; `op(a)` is `m x k`,
    /// `op(b)` is `k x n`, `c` is `m x n`, all stored without padding between rows.
    #[doc(alias = "cblas_sgemm")]
    #[allow(clippy::too_many_arguments)]
    pub fn gemm_f32(
        trans_a: Transpose,
        trans_b: Transpose,
        m: usize,
        n: usize,
        k: usize,
        alpha: f32,
        a: &[f32],
        b: &[f32],
        beta: f32,
        c: &mut [f32],
    ) {
        let (a_rows, a_cols) = if trans_a == Transpose::No {
            (m, k)
        } else {
            (k, m)
        };
        let (b_rows, b_cols) = if trans_b == Transpose::No {
            (k, n)
        } else {
            (n, k)
        };
        assert!(m <= i32::MAX as usize && n <= i32::MAX as usize && k <= i32::MAX as usize);
        assert!(a.len() >= a_rows * a_cols);
        assert!(b.len() >= b_rows * b_cols);
        assert!(c.len() >= m * n);
        if m == 0 || n == 0 {
            return;
        }
        unsafe {
            _gemm_f32(
                Order::RowMajor,
                trans_a,
                trans_b,
                m as i32,
                n as i32,
                k as i32,
                alpha,
                a.as_ptr(),
                a_cols.max(1) as i32,
                b.as_ptr(),
                b_cols.max(1) as i32,
                beta,
                c.as_mut_ptr(),
                n as i32,
            )
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn gemm() {
            // a: 2x3, b: 3x2
            let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
            let b = [7.0f32, 8.0, 9.0, 10.0, 11.0, 12.0];
            let mut c = [1.0f32; 4];
            gemm_f32(
                Transpose::No,
                Transpose::No,
                2,
                2,
                3,
                1.0,
                &a,
                &b,
                0.0,
                &mut c,
            );
            assert_eq!(c, [58.0, 64.0, 139.0, 154.0]);
            // a * a^T, accumulated
            gemm_f32(
                Transpose::No,
                Transpose::Trans,
                2,
                2,
                3,
                1.0,
                &a,
                &a,
                1.0,
                &mut c,
            );
            assert_eq!(c, [58.0 + 14.0, 64.0 + 32.0, 139.0 + 32.0, 154.0 + 77.0]);
        }
    }
}

pub mod catlas {

    unsafe extern "C-unwind" {
        #[link_name = "catlas_saxpby"]
        #[doc(alias = "catlas_saxpby")]
        pub fn _axpby_f32(
            n: isize,
            alpha: f32,
            x: *const f32,
            inc_x: isize,
            beta: f32,
            y: *mut f32,
            inc_y: isize,
        );

        #[link_name = "catlas_sset"]
        #[doc(alias = "catlas_sset")]
        pub fn _set_f32(n: isize, alpha: f32, x: *mut f32, inc_x: isize);

    }
}
