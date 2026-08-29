//! Native rust reimplementation of astroid.
//!
//! This package aims at re-implementing astroid in rust one function at a time
//! each commit implements a python function in rust and removes it from the python side

use pyo3::prelude::*;

#[pymodule]
fn _accel(_m: &Bound<'_, PyModule>) -> PyResult<()> {
    Ok(())
}
