/// Calculates the safety margin with a safety factor on the behavioral components (Equation 59.19).
///
/// The safety factor is applied to both the pre-evacuation and evacuation phases.
///
/// The handbook prints the notification term as t_a in Equations 59.18 to 59.21 without
/// defining it. It is taken here to be the notification phase, t_n in Equation 59.1.
///
/// # Arguments
///
/// * `aset` - Available safe egress time (time units)
/// * `t_d` - Time from fire ignition to detection, i.e. the detection phase (time units)
/// * `t_a` - Time from detection to notification of occupants, i.e. the notification phase (time units)
/// * `t_pe` - Time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
/// * `e` - Safety factor approximating the modeling error (dimensionless)
/// * `t_e_mod` - Modeled estimate of the time from the start of purposive evacuation movement until safety is reached (time units)
///
/// # Returns
///
/// Safety margin between ASET and the factored RSET (time units)
pub fn safety_margin(aset: f64, t_d: f64, t_a: f64, t_pe: f64, e: f64, t_e_mod: f64) -> f64 {
    aset - (t_d + t_a + e * (t_pe + t_e_mod))
}

#[cfg(not(coverage))]
pub fn safety_margin_equation(
    margin: String,
    aset: String,
    t_d: String,
    t_a: String,
    t_pe: String,
    e: String,
    t_e_mod: String,
) -> String {
    format!(
        "{} = {} - \\left[ {} + {} + {} \\cdot ({} + {}) \\right]",
        margin, aset, t_d, t_a, e, t_pe, t_e_mod
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safety_margin() {
        let result = safety_margin(1000.0, 60.0, 30.0, 120.0, 1.5, 300.0);
        assert!((result - 280.0).abs() < 1e-6);
    }
}
