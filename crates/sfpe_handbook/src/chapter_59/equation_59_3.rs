/// Calculates the required safe egress time including non-evacuation activities (Equation 59.3).
///
/// The evacuation phase of Equation 59.1 is split into travel, flow and
/// non-evacuation components.
///
/// # Arguments
///
/// * `t_d` - Time from fire ignition to detection, i.e. the detection phase (time units)
/// * `t_n` - Time from detection to notification of occupants, i.e. the notification phase (time units)
/// * `t_pe` - Time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
/// * `t_trav` - Time spent moving toward a place of safety (time units)
/// * `t_flow` - Time spent in congestion controlled by flow characteristics (time units)
/// * `t_ne` - Time spent in non-evacuation activities that do not directly contribute to moving to a place of safety (time units)
///
/// # Returns
///
/// Required safe egress time (time units)
pub fn required_safe_egress_time(
    t_d: f64,
    t_n: f64,
    t_pe: f64,
    t_trav: f64,
    t_flow: f64,
    t_ne: f64,
) -> f64 {
    t_d + t_n + t_pe + (t_trav + t_flow + t_ne)
}

#[cfg(not(coverage))]
pub fn required_safe_egress_time_equation(
    rset: String,
    t_d: String,
    t_n: String,
    t_pe: String,
    t_trav: String,
    t_flow: String,
    t_ne: String,
) -> String {
    format!(
        "{} = {} + {} + {} + ({} + {} + {})",
        rset, t_d, t_n, t_pe, t_trav, t_flow, t_ne
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_required_safe_egress_time() {
        let result = required_safe_egress_time(60.0, 30.0, 120.0, 90.0, 200.0, 15.0);
        assert!((result - 515.0).abs() < 1e-6);
    }
}
