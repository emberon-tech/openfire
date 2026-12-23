use pyo3::prelude::*;

use openfire::sfpe_handbook::chapter_59::equation_59_2 as rust_equation_59_2;

#[pyfunction]
/// Calculates the escape phase time (Equation 59.2).
///
/// The escape phase combines the pre-evacuation and evacuation phases of the RSET.
///
/// .. math::
///
///    t_{esc} = t_{p-e} + t_e
///
/// where:
///
/// - :math:`t_{esc}` is the time of the escape phase (time units)
/// - :math:`t_{p-e}` is the time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
/// - :math:`t_e` is the time from the start of purposive evacuation movement until safety is reached, i.e. the evacuation phase (time units)
///
/// Args:
///     t_pe (float): Time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
///     t_e (float): Time from the start of purposive evacuation movement until safety is reached, i.e. the evacuation phase (time units)
///
/// Returns:
///     float: Time of the escape phase (time units)
///
/// Example:
///     >>> import ofire
///     >>> result = ofire.sfpe_handbook.chapter_59.equation_59_2.escape_time(1.0, 25.3)
///     >>> print(f"{result:.1f}")
fn escape_time(t_pe: f64, t_e: f64) -> PyResult<f64> {
    Ok(rust_equation_59_2::escape_time(t_pe, t_e))
}

#[pymodule]
/// Equation 59.2 - Escape Time.
pub fn equation_59_2(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(pyo3::wrap_pyfunction!(escape_time, m)?)?;
    Ok(())
}
