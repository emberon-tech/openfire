use pyo3::prelude::*;

use openfire::sfpe_handbook::chapter_59::equation_59_4 as rust_equation_59_4;

#[pyfunction]
/// Calculates the required safe egress time using the basic hydraulic model (Equation 59.4).
///
/// This is Equation 59.3 without the time spent in non-evacuation activities, which
/// the basic hydraulic model does not represent.
///
/// .. math::
///
///    RSET = t_d + t_n + t_{p-e} + (t_{trav} + t_{flow})
///
/// where:
///
/// - :math:`RSET` is the required safe egress time (time units)
/// - :math:`t_d` is the time from fire ignition to detection, i.e. the detection phase (time units)
/// - :math:`t_n` is the time from detection to notification of occupants, i.e. the notification phase (time units)
/// - :math:`t_{p-e}` is the time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
/// - :math:`t_{trav}` is the time spent moving toward a place of safety (time units)
/// - :math:`t_{flow}` is the time spent in congestion controlled by flow characteristics (time units)
///
/// Args:
///     t_d (float): Time from fire ignition to detection, i.e. the detection phase (time units)
///     t_n (float): Time from detection to notification of occupants, i.e. the notification phase (time units)
///     t_pe (float): Time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
///     t_trav (float): Time spent moving toward a place of safety (time units)
///     t_flow (float): Time spent in congestion controlled by flow characteristics (time units)
///
/// Returns:
///     float: Required safe egress time (time units)
///
/// Example:
///     >>> import ofire
///     >>> result = ofire.sfpe_handbook.chapter_59.equation_59_4.required_safe_egress_time(60.0, 30.0, 120.0, 90.0, 200.0)
///     >>> print(f"{result:.1f}")
fn required_safe_egress_time(
    t_d: f64,
    t_n: f64,
    t_pe: f64,
    t_trav: f64,
    t_flow: f64,
) -> PyResult<f64> {
    Ok(rust_equation_59_4::required_safe_egress_time(
        t_d, t_n, t_pe, t_trav, t_flow,
    ))
}

#[pymodule]
/// Equation 59.4 - Required Safe Egress Time (Basic Hydraulic Model).
pub fn equation_59_4(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(pyo3::wrap_pyfunction!(required_safe_egress_time, m)?)?;
    Ok(())
}
