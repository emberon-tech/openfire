/// Calculates the required safe egress time (RSET) (Equation 59.1).
///
/// RSET is the sum of the detection, notification, pre-evacuation and evacuation phases.
///
/// # Arguments
///
/// * `t_d` - Time from fire ignition to detection, i.e. the detection phase (time units)
/// * `t_n` - Time from detection to notification of occupants, i.e. the notification phase (time units)
/// * `t_pe` - Time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
/// * `t_e` - Time from the start of purposive evacuation movement until safety is reached, i.e. the evacuation phase (time units)
///
/// # Returns
///
/// Required safe egress time (time units)
pub fn required_safe_egress_time(t_d: f64, t_n: f64, t_pe: f64, t_e: f64) -> f64 {
    t_d + t_n + t_pe + t_e
}

#[cfg(not(coverage))]
pub fn required_safe_egress_time_equation(
    rset: String,
    t_d: String,
    t_n: String,
    t_pe: String,
    t_e: String,
) -> String {
    format!("{} = {} + {} + {} + {}", rset, t_d, t_n, t_pe, t_e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_required_safe_egress_time() {
        let result = required_safe_egress_time(60.0, 30.0, 120.0, 300.0);
        assert!((result - 510.0).abs() < 1e-6);
    }
}
