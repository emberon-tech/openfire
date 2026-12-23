use pyo3::prelude::*;

use openfire::sfpe_handbook::chapter_59::equation_59_17 as rust_equation_59_17;

#[pyfunction]
/// Calculates the actual evacuation movement time from the modeled time (Equation 59.17).
///
/// The modeling error accounts for factors excluded from the model that prolong
/// evacuation. The handbook states that it is greater than 1 in reality.
///
/// .. math::
///
///    t_e^{act} = t_e^{mod} \cdot e
///
/// where:
///
/// - :math:`t_e^{act}` is the actual time from the start of purposive evacuation movement until safety is reached (time units)
/// - :math:`t_e^{mod}` is the modeled estimate of the time from the start of purposive evacuation movement until safety is reached (time units)
/// - :math:`e` is the modeling error (dimensionless)
///
/// Args:
///     t_e_mod (float): Modeled estimate of the time from the start of purposive evacuation movement until safety is reached (time units)
///     e (float): Modeling error (dimensionless)
///
/// Returns:
///     float: Actual time from the start of purposive evacuation movement until safety is reached (time units)
///
/// Example:
///     >>> import ofire
///     >>> result = ofire.sfpe_handbook.chapter_59.equation_59_17.actual_evacuation_time(300.0, 1.5)
///     >>> print(f"{result:.1f}")
fn actual_evacuation_time(t_e_mod: f64, e: f64) -> PyResult<f64> {
    Ok(rust_equation_59_17::actual_evacuation_time(t_e_mod, e))
}

#[pymodule]
/// Equation 59.17 - Actual Evacuation Movement Time.
pub fn equation_59_17(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(pyo3::wrap_pyfunction!(actual_evacuation_time, m)?)?;
    Ok(())
}
