use pyo3::prelude::*;

use openfire::sfpe_handbook::chapter_59::equation_59_3 as rust_equation_59_3;

#[pyfunction]
/// Calculates the required safe egress time including non-evacuation activities (Equation 59.3).
///
/// The evacuation phase of Equation 59.1 is split into travel, flow and
/// non-evacuation components.
///
/// .. math::
///
///    RSET = t_d + t_n + t_{p-e} + (t_{trav} + t_{flow} + t_{n-e})
///
/// where:
///
/// - :math:`RSET` is the required safe egress time (time units)
/// - :math:`t_d` is the time from fire ignition to detection, i.e. the detection phase (time units)
/// - :math:`t_n` is the time from detection to notification of occupants, i.e. the notification phase (time units)
/// - :math:`t_{p-e}` is the time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
/// - :math:`t_{trav}` is the time spent moving toward a place of safety (time units)
/// - :math:`t_{flow}` is the time spent in congestion controlled by flow characteristics (time units)
/// - :math:`t_{n-e}` is the time spent in non-evacuation activities that do not directly contribute to moving to a place of safety (time units)
///
/// Args:
///     t_d (float): Time from fire ignition to detection, i.e. the detection phase (time units)
///     t_n (float): Time from detection to notification of occupants, i.e. the notification phase (time units)
///     t_pe (float): Time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
///     t_trav (float): Time spent moving toward a place of safety (time units)
///     t_flow (float): Time spent in congestion controlled by flow characteristics (time units)
///     t_ne (float): Time spent in non-evacuation activities that do not directly contribute to moving to a place of safety (time units)
///
/// Returns:
///     float: Required safe egress time (time units)
///
/// Example:
///     >>> import ofire
///     >>> result = ofire.sfpe_handbook.chapter_59.equation_59_3.required_safe_egress_time(60.0, 30.0, 120.0, 90.0, 200.0, 15.0)
///     >>> print(f"{result:.1f}")
fn required_safe_egress_time(
    t_d: f64,
    t_n: f64,
    t_pe: f64,
    t_trav: f64,
    t_flow: f64,
    t_ne: f64,
) -> PyResult<f64> {
    Ok(rust_equation_59_3::required_safe_egress_time(
        t_d, t_n, t_pe, t_trav, t_flow, t_ne,
    ))
}

#[pymodule]
/// Equation 59.3 - Required Safe Egress Time (Including Non-Evacuation Activities).
pub fn equation_59_3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(pyo3::wrap_pyfunction!(required_safe_egress_time, m)?)?;
    Ok(())
}
