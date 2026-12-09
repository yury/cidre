//! Basic Neural Network Subroutines (Accelerate): n-dimensional array descriptors and
//! direct-apply routines.

use std::ffi::c_void;

/// The maximum number of dimensions of a tensor.
#[doc(alias = "BNNS_MAX_TENSOR_DIMENSION")]
pub const MAX_TENSOR_DIMENSION: usize = 8;

/// Storage data type.
#[doc(alias = "BNNSDataType")]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[repr(transparent)]
pub struct DType(pub u32);

impl DType {
    #[doc(alias = "BNNSDataTypeFloatBit")]
    pub const FLOAT_BIT: u32 = 0x10000;
    #[doc(alias = "BNNSDataTypeIntBit")]
    pub const INT_BIT: u32 = 0x20000;
    #[doc(alias = "BNNSDataTypeUIntBit")]
    pub const UINT_BIT: u32 = 0x40000;
    #[doc(alias = "BNNSDataTypeIndexedBit")]
    pub const INDEXED_BIT: u32 = 0x80000;
    #[doc(alias = "BNNSDataTypeMiscellaneousBit")]
    pub const MISC_BIT: u32 = 0x100000;

    #[doc(alias = "BNNSDataTypeFloat16")]
    pub const F16: Self = Self(Self::FLOAT_BIT | 16);
    #[doc(alias = "BNNSDataTypeFloat32")]
    pub const F32: Self = Self(Self::FLOAT_BIT | 32);
    #[doc(alias = "BNNSDataTypeBFloat16")]
    pub const BF16: Self = Self(Self::FLOAT_BIT | 0x8000 | 16);

    #[doc(alias = "BNNSDataTypeInt8")]
    pub const I8: Self = Self(Self::INT_BIT | 8);
    #[doc(alias = "BNNSDataTypeInt16")]
    pub const I16: Self = Self(Self::INT_BIT | 16);
    #[doc(alias = "BNNSDataTypeInt32")]
    pub const I32: Self = Self(Self::INT_BIT | 32);
    #[doc(alias = "BNNSDataTypeInt64")]
    pub const I64: Self = Self(Self::INT_BIT | 64);

    #[doc(alias = "BNNSDataTypeUInt8")]
    pub const U8: Self = Self(Self::UINT_BIT | 8);
    #[doc(alias = "BNNSDataTypeUInt16")]
    pub const U16: Self = Self(Self::UINT_BIT | 16);
    #[doc(alias = "BNNSDataTypeUInt32")]
    pub const U32: Self = Self(Self::UINT_BIT | 32);
    #[doc(alias = "BNNSDataTypeUInt64")]
    pub const U64: Self = Self(Self::UINT_BIT | 64);

    #[doc(alias = "BNNSDataTypeBoolean")]
    pub const BOOL: Self = Self(Self::MISC_BIT | 8);

    /// Size of one value in bits.
    #[inline]
    pub const fn bits(self) -> usize {
        (self.0 & 0x7fff) as usize
    }
}

/// The dimension of an array and how its values are stored.
#[doc(alias = "BNNSDataLayout")]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[repr(transparent)]
pub struct DataLayout(pub u32);

impl DataLayout {
    /// One-dimensional vector.
    #[doc(alias = "BNNSDataLayoutVector")]
    pub const VECTOR: Self = Self(0x10000);
    #[doc(alias = "BNNSDataLayout1DLastMajor")]
    pub const _1D_LAST_MAJOR: Self = Self(0x18000);
    #[doc(alias = "BNNSDataLayout1DFirstMajor")]
    pub const _1D_FIRST_MAJOR: Self = Self(0x18001);

    /// Two-dimensional matrix stored row by row: `size[0]` is the number of columns,
    /// `size[1]` is the number of rows.
    #[doc(alias = "BNNSDataLayoutRowMajorMatrix")]
    pub const ROW_MAJOR_MATRIX: Self = Self(0x20000);
    /// Two-dimensional matrix stored column by column: `size[0]` is the number of rows,
    /// `size[1]` is the number of columns.
    #[doc(alias = "BNNSDataLayoutColumnMajorMatrix")]
    pub const COLUMN_MAJOR_MATRIX: Self = Self(0x20001);
    #[doc(alias = "BNNSDataLayout2DLastMajor")]
    pub const _2D_LAST_MAJOR: Self = Self(0x28000);
    #[doc(alias = "BNNSDataLayout2DFirstMajor")]
    pub const _2D_FIRST_MAJOR: Self = Self(0x28001);

    #[doc(alias = "BNNSDataLayoutImageCHW")]
    pub const IMAGE_CHW: Self = Self(0x30000);
    #[doc(alias = "BNNSDataLayoutSNE")]
    pub const SNE: Self = Self(0x30001);
    #[doc(alias = "BNNSDataLayoutNSE")]
    pub const NSE: Self = Self(0x30002);
    #[doc(alias = "BNNSDataLayout3DLastMajor")]
    pub const _3D_LAST_MAJOR: Self = Self(0x38000);
    #[doc(alias = "BNNSDataLayout3DFirstMajor")]
    pub const _3D_FIRST_MAJOR: Self = Self(0x38001);

    #[doc(alias = "BNNSDataLayoutConvolutionWeightsOIHW")]
    pub const CONVOLUTION_WEIGHTS_OIHW: Self = Self(0x40000);
    #[doc(alias = "BNNSDataLayout4DLastMajor")]
    pub const _4D_LAST_MAJOR: Self = Self(0x48000);
    #[doc(alias = "BNNSDataLayout4DFirstMajor")]
    pub const _4D_FIRST_MAJOR: Self = Self(0x48001);

    /// The number of dimensions.
    #[inline]
    pub const fn rank(self) -> usize {
        (self.0 >> 16) as usize
    }
}

/// Flags that control some behaviors of an n-dimensional array.
#[doc(alias = "BNNSNDArrayFlags")]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
#[repr(transparent)]
pub struct NdArrayFlags(pub u32);

impl NdArrayFlags {
    #[doc(alias = "BNNSNDArrayFlagBackpropSet")]
    pub const BACKPROP_SET: Self = Self(0);
    #[doc(alias = "BNNSNDArrayFlagBackpropAccumulate")]
    pub const BACKPROP_ACCUMULATE: Self = Self(1);
}

/// Generic n-dimensional array.
///
/// The descriptor doesn't own the data it points to.
#[doc(alias = "BNNSNDArrayDescriptor")]
#[derive(Debug, Copy, Clone)]
#[repr(C)]
pub struct NdArrayDesc {
    pub flags: NdArrayFlags,
    pub layout: DataLayout,
    /// The number of values in each dimension.
    pub size: [usize; MAX_TENSOR_DIMENSION],
    /// The increment (in values) between a value and the next in each dimension;
    /// 0 means contiguous.
    pub stride: [usize; MAX_TENSOR_DIMENSION],
    pub data: *mut c_void,
    pub data_type: DType,
    pub table_data: *mut c_void,
    pub table_data_type: DType,
    /// 0.0 is treated as 1.0.
    pub data_scale: f32,
    pub data_bias: f32,
}

impl NdArrayDesc {
    /// A contiguous row-major `rows x cols` matrix of `data_type` values at `data`.
    #[inline]
    pub const fn row_major_matrix(
        rows: usize,
        cols: usize,
        data_type: DType,
        data: *mut c_void,
    ) -> Self {
        let mut size = [0usize; MAX_TENSOR_DIMENSION];
        size[0] = cols;
        size[1] = rows;
        Self {
            flags: NdArrayFlags::BACKPROP_SET,
            layout: DataLayout::ROW_MAJOR_MATRIX,
            size,
            stride: [0; MAX_TENSOR_DIMENSION],
            data,
            data_type,
            table_data: std::ptr::null_mut(),
            table_data_type: DType(0),
            data_scale: 1.0,
            data_bias: 0.0,
        }
    }
}

/// Common filter parameters.
#[doc(alias = "BNNSFilterParameters")]
#[derive(Debug, Copy, Clone)]
#[repr(C)]
pub struct FilterParams {
    /// A logical OR of zero or more values from `BNNSFlags`.
    pub flags: u32,
    /// 0 - use the best number of threads for the current machine.
    pub n_threads: usize,
    pub alloc_memory:
        Option<extern "C" fn(memptr: *mut *mut c_void, alignment: usize, size: usize) -> i32>,
    pub free_memory: Option<extern "C" fn(ptr: *mut c_void)>,
}

/// Returns the required workspace size in bytes for a call to [`mat_mul`] with the given
/// parameters, or `None` if the parameters are invalid. The data pointers of the descriptors
/// are not accessed.
#[doc(alias = "BNNSMatMulWorkspaceSize")]
#[inline]
pub fn mat_mul_workspace_size(
    trans_a: bool,
    trans_b: bool,
    alpha: f32,
    a: &NdArrayDesc,
    b: &NdArrayDesc,
    out: &NdArrayDesc,
    filter_params: Option<&FilterParams>,
) -> Option<usize> {
    let res = unsafe { BNNSMatMulWorkspaceSize(trans_a, trans_b, alpha, a, b, out, filter_params) };
    if res < 0 { None } else { Some(res as usize) }
}

/// Directly applies a broadcast matrix multiplication: `out = alpha * op(a) * op(b)`,
/// on the final two indices of each operand.
///
/// # Safety
///
/// The descriptors must point to valid data of the described shapes and types, `out` must
/// not alias the inputs, and `workspace`, if not null, must be at least
/// [`mat_mul_workspace_size`] bytes.
#[doc(alias = "BNNSMatMul")]
#[inline]
pub unsafe fn mat_mul(
    trans_a: bool,
    trans_b: bool,
    alpha: f32,
    a: &NdArrayDesc,
    b: &NdArrayDesc,
    out: &NdArrayDesc,
    workspace: *mut c_void,
    filter_params: Option<&FilterParams>,
) -> Result<(), i32> {
    let res = unsafe { BNNSMatMul(trans_a, trans_b, alpha, a, b, out, workspace, filter_params) };
    if res == 0 { Ok(()) } else { Err(res) }
}

#[link(name = "Accelerate", kind = "framework")]
unsafe extern "C-unwind" {
    fn BNNSMatMulWorkspaceSize(
        trans_a: bool,
        trans_b: bool,
        alpha: f32,
        a: *const NdArrayDesc,
        b: *const NdArrayDesc,
        out: *const NdArrayDesc,
        filter_params: Option<&FilterParams>,
    ) -> isize;

    fn BNNSMatMul(
        trans_a: bool,
        trans_b: bool,
        alpha: f32,
        a: *const NdArrayDesc,
        b: *const NdArrayDesc,
        out: *const NdArrayDesc,
        workspace: *mut c_void,
        filter_params: Option<&FilterParams>,
    ) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout() {
        assert_eq!(std::mem::size_of::<NdArrayDesc>(), 176);
        assert_eq!(DType::F16.bits(), 16);
        assert_eq!(DataLayout::ROW_MAJOR_MATRIX.rank(), 2);
    }

    #[test]
    fn mat_mul_f32() {
        // a: 2x3, b: 2x3, out = a * b^T
        let mut a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0];
        let mut b = [1.0f32, 0.0, 1.0, 0.0, 2.0, 0.0];
        let mut c = [0.0f32; 4];
        let da = NdArrayDesc::row_major_matrix(2, 3, DType::F32, a.as_mut_ptr().cast());
        let db = NdArrayDesc::row_major_matrix(2, 3, DType::F32, b.as_mut_ptr().cast());
        let dc = NdArrayDesc::row_major_matrix(2, 2, DType::F32, c.as_mut_ptr().cast());
        let size = mat_mul_workspace_size(false, true, 1.0, &da, &db, &dc, None).unwrap();
        let mut ws = vec![0u64; size.div_ceil(8)];
        unsafe {
            mat_mul(
                false,
                true,
                1.0,
                &da,
                &db,
                &dc,
                ws.as_mut_ptr().cast(),
                None,
            )
            .unwrap()
        };
        assert_eq!(c, [4.0, 4.0, 10.0, 10.0]);
    }
}
