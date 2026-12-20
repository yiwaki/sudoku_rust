//! Python bindings for the Sudoku solver.
//!
//! This layer validates the NumPy arrays passed from Python, converts them to
//! and from `Matrix`, and maps failures to `ValueError`. The solver itself is
//! in the `sudoku` module.

use numpy::ndarray::{Array2, ArrayView2, arr2};
use numpy::{IntoPyArray, PyArray2, PyReadonlyArray2, PyUntypedArrayMethods};
use pyo3::exceptions::PyValueError;
use pyo3::types::{PyModule, PyModuleMethods};
use pyo3::{Bound, PyResult, Python, pyfunction, pymodule, wrap_pyfunction};
use std::array;

mod sudoku;
use sudoku::matrix::bitmap::Bitmap;
use sudoku::matrix::{MATRIX_SIZE, Matrix};

/// Copy a 2-D array view into a matrix.
///
/// Panics if the view is smaller than 9x9, so the shape must be checked
/// beforehand, as [`to_matrix`] does.
impl From<&ArrayView2<'_, Bitmap>> for Matrix {
    fn from(x: &ArrayView2<Bitmap>) -> Self {
        array::from_fn(|row| array::from_fn(|col| x[[row, col]])).into()
    }
}

impl Matrix {
    /// Convert the matrix to a 2-D array that can be handed over to NumPy.
    fn into_ndarray(self) -> Array2<Bitmap> {
        arr2(&*self)
    }
}

/// Convert the input array to a matrix, or raise `ValueError` if its shape
/// is wrong or it has a value other than 0-9.
fn to_matrix(x: &PyReadonlyArray2<Bitmap>) -> PyResult<Matrix> {
    (x.shape() == [MATRIX_SIZE, MATRIX_SIZE])
        .then(|| Matrix::from(&x.as_array()))
        .ok_or_else(|| {
            PyValueError::new_err(format!(
                "Input array must be of shape ({0}, {0})",
                MATRIX_SIZE
            ))
        })
        .and_then(|matrix| {
            matrix
                .iter()
                .flatten()
                .all(|&cell| usize::from(cell) <= MATRIX_SIZE)
                .then_some(matrix)
                .ok_or_else(|| {
                    PyValueError::new_err(format!(
                        "Input values must be between 0 and {}",
                        MATRIX_SIZE
                    ))
                })
        })
}

/// Solve a Sudoku puzzle.
///
/// `problem` is a 9x9 uint16 array in which 0 represents an empty cell.
/// Returns the solution as a new array of the same shape. If the puzzle has
/// more than one solution, only one of them is returned.
///
/// Raises ValueError if the shape or a value is invalid, or if the puzzle has
/// no solution.
#[pyfunction(name = "solve")]
fn wrap_solve<'py>(
    py: Python<'py>,
    problem: PyReadonlyArray2<Bitmap>,
) -> PyResult<Bound<'py, PyArray2<Bitmap>>> {
    to_matrix(&problem)?
        .solve()
        .map(|solution| solution.into_ndarray().into_pyarray(py))
        .ok_or_else(|| PyValueError::new_err("No solution found"))
}

/// Check whether a 9x9 uint16 array is a valid, completed Sudoku solution.
///
/// Returns False if a cell is empty (0) or a digit is repeated in a row,
/// column or square.
///
/// Raises ValueError if the shape or a value is invalid.
#[pyfunction(name = "check")]
fn wrap_check(solution: PyReadonlyArray2<Bitmap>) -> PyResult<bool> {
    to_matrix(&solution).map(|x| x.check())
}

/// A Sudoku solver implemented in Rust.
#[pymodule]
fn sudoku_rust(_py: Python, m: &Bound<PyModule>) -> PyResult<()> {
    // The package version is defined only in Cargo.toml.
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_function(wrap_pyfunction!(wrap_solve, m)?)?;
    m.add_function(wrap_pyfunction!(wrap_check, m)?)?;
    Ok(())
}
