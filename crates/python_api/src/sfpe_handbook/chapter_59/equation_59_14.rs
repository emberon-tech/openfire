use pyo3::prelude::*;

use openfire::sfpe_handbook::chapter_59::equation_59_14 as rust_equation_59_14;

#[pyfunction]
/// Calculates the specific flow in one route departing from a general transition point (Equation 59.14).
///
/// Conservation of flow across a transition point with any number of incoming and
/// outgoing routes, rearranged for the specific flow in one outgoing route. The flows
/// in all other outgoing routes must be known. A negative result means that the other
/// outgoing flows exceed the total incoming flow.
///
/// The result is not limited to the maximum specific flow Fsm of the outgoing route
/// (Table 59.5). Where it exceeds Fsm, the handbook uses Fsm as the outgoing specific flow
/// and a queue forms at the incoming side of the transition point.
///
/// The handbook gives the general relationship as:
///
/// .. math::
///
///    \sum_{i=1}^{n} F_{s(in-i)} \cdot W_{e(in-i)} = \sum_{j=1}^{m} F_{s(out-j)} \cdot W_{e(out-j)}
///
/// Solved for outgoing route 1:
///
/// .. math::
///
///    F_{s(out-1)} = \frac{\sum_{i=1}^{n} F_{s(in-i)} \cdot W_{e(in-i)} - \sum_{j=2}^{m} F_{s(out-j)} \cdot W_{e(out-j)}}{W_{e(out-1)}}
///
/// where:
///
/// - :math:`F_{s(in-i)}` is the specific flow in incoming route i (persons/min/ft or persons/s/m)
/// - :math:`W_{e(in-i)}` is the effective width of incoming route i (ft or m)
/// - :math:`F_{s(out-j)}` is the specific flow in outgoing route j (persons/min/ft or persons/s/m)
/// - :math:`W_{e(out-j)}` is the effective width of outgoing route j (ft or m)
///
/// Args:
///     inflows (list[tuple[float, float]]): Specific flow and effective width of each incoming route
///     other_outflows (list[tuple[float, float]]): Specific flow and effective width of each other outgoing route; empty if there is only one
///     we_out (float): Effective width of the outgoing route being solved for (ft or m)
///
/// Returns:
///     float: Specific flow in the outgoing route being solved for (persons/min/ft or persons/s/m)
///
/// Example:
///     >>> import ofire
///     >>> result = ofire.sfpe_handbook.chapter_59.equation_59_14.specific_flow_out_general([(1.0, 2.0), (0.5, 1.0)], [(0.8, 1.5)], 1.3)
///     >>> print(f"{result:.2f} persons/s/m")
fn specific_flow_out_general(
    inflows: Vec<(f64, f64)>,
    other_outflows: Vec<(f64, f64)>,
    we_out: f64,
) -> PyResult<f64> {
    Ok(rust_equation_59_14::specific_flow_out_general(
        inflows,
        other_outflows,
        we_out,
    ))
}

#[pymodule]
/// Equation 59.14 - Specific Flow at a General Transition Point.
pub fn equation_59_14(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(pyo3::wrap_pyfunction!(specific_flow_out_general, m)?)?;
    Ok(())
}
