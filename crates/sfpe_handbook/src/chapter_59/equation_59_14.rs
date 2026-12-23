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
/// # Arguments
///
/// * `inflows` - Specific flow and effective width (Fs, We) of each incoming route (persons/min/ft and ft, or persons/s/m and m)
/// * `other_outflows` - Specific flow and effective width (Fs, We) of each other outgoing route; empty if there is only one
/// * `we_out` - Effective width of the outgoing route being solved for (ft or m)
///
/// # Returns
///
/// Specific flow in the outgoing route being solved for (persons/min/ft or persons/s/m)
pub fn specific_flow_out_general(
    inflows: Vec<(f64, f64)>,
    other_outflows: Vec<(f64, f64)>,
    we_out: f64,
) -> f64 {
    let total_in: f64 = inflows.iter().map(|(fs, we)| fs * we).sum();
    let total_other_out: f64 = other_outflows.iter().map(|(fs, we)| fs * we).sum();
    (total_in - total_other_out) / we_out
}

#[cfg(not(coverage))]
pub fn specific_flow_out_general_equation(
    fs_out: String,
    inflows: Vec<(String, String)>,
    other_outflows: Vec<(String, String)>,
    we_out: String,
) -> String {
    let join = |routes: Vec<(String, String)>, separator: &str| {
        routes
            .iter()
            .map(|(fs, we)| format!("{} \\cdot {}", fs, we))
            .collect::<Vec<String>>()
            .join(separator)
    };
    let mut numerator = join(inflows, " + ");
    if !other_outflows.is_empty() {
        numerator = format!("{} - {}", numerator, join(other_outflows, " - "));
    }
    format!("{} = \\frac{{{}}}{{{}}}", fs_out, numerator, we_out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_specific_flow_out_general_merging() {
        // Handbook second-order example, step 6: [(24 * 2) + (18 * 2.66)] / 2.66 = 36 persons/min/ft
        // (before the handbook limits it to Fsm = 18.5)
        let result = specific_flow_out_general(vec![(24.0, 2.0), (18.0, 2.66)], vec![], 2.66);
        assert!((result - 36.0).abs() < 0.05);
    }

    #[test]
    fn test_specific_flow_out_general_branching() {
        // (1.0 * 2.0 + 0.5 * 1.0 - 0.8 * 1.5) / 1.3 = 1.0
        let result = specific_flow_out_general(vec![(1.0, 2.0), (0.5, 1.0)], vec![(0.8, 1.5)], 1.3);
        assert!((result - 1.0).abs() < 1e-6);
    }
}
