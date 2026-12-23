pub mod equation_59_1;
pub mod equation_59_10;
pub mod equation_59_11;
pub mod equation_59_12;
pub mod equation_59_13;
pub mod equation_59_14;
pub mod equation_59_15;
pub mod equation_59_16;
pub mod equation_59_17;
pub mod equation_59_18;
pub mod equation_59_19;
pub mod equation_59_2;
pub mod equation_59_20;
pub mod equation_59_21;
pub mod equation_59_3;
pub mod equation_59_4;
pub mod equation_59_5;
pub mod equation_59_6;
pub mod equation_59_7;
pub mod equation_59_8;
pub mod equation_59_9;

use pyo3::prelude::*;
use pyo3::wrap_pymodule;

#[pymodule]
/// This chapter contains equations for the hydraulic model of emergency movement.
pub fn chapter_59(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_wrapped(wrap_pymodule!(equation_59_1::equation_59_1))?;
    m.add_wrapped(wrap_pymodule!(equation_59_2::equation_59_2))?;
    m.add_wrapped(wrap_pymodule!(equation_59_3::equation_59_3))?;
    m.add_wrapped(wrap_pymodule!(equation_59_4::equation_59_4))?;
    m.add_wrapped(wrap_pymodule!(equation_59_5::equation_59_5))?;
    m.add_wrapped(wrap_pymodule!(equation_59_6::equation_59_6))?;
    m.add_wrapped(wrap_pymodule!(equation_59_7::equation_59_7))?;
    m.add_wrapped(wrap_pymodule!(equation_59_8::equation_59_8))?;
    m.add_wrapped(wrap_pymodule!(equation_59_9::equation_59_9))?;
    m.add_wrapped(wrap_pymodule!(equation_59_10::equation_59_10))?;
    m.add_wrapped(wrap_pymodule!(equation_59_11::equation_59_11))?;
    m.add_wrapped(wrap_pymodule!(equation_59_12::equation_59_12))?;
    m.add_wrapped(wrap_pymodule!(equation_59_13::equation_59_13))?;
    m.add_wrapped(wrap_pymodule!(equation_59_14::equation_59_14))?;
    m.add_wrapped(wrap_pymodule!(equation_59_15::equation_59_15))?;
    m.add_wrapped(wrap_pymodule!(equation_59_16::equation_59_16))?;
    m.add_wrapped(wrap_pymodule!(equation_59_17::equation_59_17))?;
    m.add_wrapped(wrap_pymodule!(equation_59_18::equation_59_18))?;
    m.add_wrapped(wrap_pymodule!(equation_59_19::equation_59_19))?;
    m.add_wrapped(wrap_pymodule!(equation_59_20::equation_59_20))?;
    m.add_wrapped(wrap_pymodule!(equation_59_21::equation_59_21))?;
    Ok(())
}
