use pyo3::prelude::*;

use openfire::sfpe_handbook::chapter_59::equation_59_1 as rust_equation_59_1;

#[pyfunction]
/// Calculates the required safe egress time (RSET) (Equation 59.1).
///
/// RSET is the sum of the detection, notification, pre-evacuation and evacuation phases.
///
/// .. math::
///
///    RSET = t_d + t_n + t_{p-e} + t_e
///
/// where:
///
/// - :math:`RSET` is the required safe egress time (time units)
/// - :math:`t_d` is the time from fire ignition to detection, i.e. the detection phase (time units)
/// - :math:`t_n` is the time from detection to notification of occupants, i.e. the notification phase (time units)
/// - :math:`t_{p-e}` is the time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
/// - :math:`t_e` is the time from the start of purposive evacuation movement until safety is reached, i.e. the evacuation phase (time units)
///
/// Args:
///     t_d (float): Time from fire ignition to detection, i.e. the detection phase (time units)
///     t_n (float): Time from detection to notification of occupants, i.e. the notification phase (time units)
///     t_pe (float): Time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
///     t_e (float): Time from the start of purposive evacuation movement until safety is reached, i.e. the evacuation phase (time units)
///
/// Returns:
///     float: Required safe egress time (time units)
///
/// Example:
///     >>> import ofire
///     >>> result = ofire.sfpe_handbook.chapter_59.equation_59_1.required_safe_egress_time(60.0, 30.0, 120.0, 300.0)
///     >>> print(f"{result:.1f}")
fn required_safe_egress_time(t_d: f64, t_n: f64, t_pe: f64, t_e: f64) -> PyResult<f64> {
    Ok(rust_equation_59_1::required_safe_egress_time(
        t_d, t_n, t_pe, t_e,
    ))
}

#[pymodule]
/// Equation 59.1 - Required Safe Egress Time.
pub fn equation_59_1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(pyo3::wrap_pyfunction!(required_safe_egress_time, m)?)?;
    Ok(())
}
