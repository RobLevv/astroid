//! Native rust reimplementation of astroid.
//!
//! This package aims at re-implementing astroid in rust one function at a time
//! each commit implements a python function in rust and removes it from the python side

mod nodes_of_class;

use pyo3::prelude::*;

#[pymodule]
fn _accel(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(nodes_of_class::nodes_of_class, m)?)?;
    Ok(())
}
