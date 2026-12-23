use pyo3::prelude::*;

use openfire::sfpe_handbook::chapter_59::equation_59_21 as rust_equation_59_21;

#[pyfunction]
/// Calculates the safety margin with separate technical and behavioral safety factors (Equation 59.21).
///
/// One safety factor is applied to the detection and notification phases, and another
/// to the pre-evacuation and evacuation phases.
///
/// The handbook prints the notification term as t_a in Equations 59.18 to 59.21 without
/// defining it. It is taken here to be the notification phase, t_n in Equation 59.1.
///
/// .. math::
///
///    \text{Safety margin} = ASET - \left[ e'_1 \cdot (t_d + t_a) + e'_2 \cdot (t_{p-e} + t_e^{mod}) \right]
///
/// where:
///
/// - :math:`\text{Safety margin}` is the safety margin between ASET and the factored RSET (time units)
/// - :math:`ASET` is the available safe egress time (time units)
/// - :math:`e'_1` is the safety factor for the detection and notification phases (dimensionless)
/// - :math:`t_d` is the time from fire ignition to detection, i.e. the detection phase (time units)
/// - :math:`t_a` is the time from detection to notification of occupants, i.e. the notification phase (time units)
/// - :math:`e'_2` is the safety factor for the pre-evacuation and evacuation phases (dimensionless)
/// - :math:`t_{p-e}` is the time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
/// - :math:`t_e^{mod}` is the modeled estimate of the time from the start of purposive evacuation movement until safety is reached (time units)
///
/// Args:
///     aset (float): Available safe egress time (time units)
///     e_1 (float): Safety factor for the detection and notification phases (dimensionless)
///     t_d (float): Time from fire ignition to detection, i.e. the detection phase (time units)
///     t_a (float): Time from detection to notification of occupants, i.e. the notification phase (time units)
///     e_2 (float): Safety factor for the pre-evacuation and evacuation phases (dimensionless)
///     t_pe (float): Time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
///     t_e_mod (float): Modeled estimate of the time from the start of purposive evacuation movement until safety is reached (time units)
///
/// Returns:
///     float: Safety margin between ASET and the factored RSET (time units)
///
/// Example:
///     >>> import ofire
///     >>> result = ofire.sfpe_handbook.chapter_59.equation_59_21.safety_margin(1000.0, 1.2, 60.0, 30.0, 1.5, 120.0, 300.0)
///     >>> print(f"{result:.1f}")
fn safety_margin(
    aset: f64,
    e_1: f64,
    t_d: f64,
    t_a: f64,
    e_2: f64,
    t_pe: f64,
    t_e_mod: f64,
) -> PyResult<f64> {
    Ok(rust_equation_59_21::safety_margin(
        aset, e_1, t_d, t_a, e_2, t_pe, t_e_mod,
    ))
}

#[pymodule]
/// Equation 59.21 - Safety Margin (Separate Safety Factors).
pub fn equation_59_21(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(pyo3::wrap_pyfunction!(safety_margin, m)?)?;
    Ok(())
}
