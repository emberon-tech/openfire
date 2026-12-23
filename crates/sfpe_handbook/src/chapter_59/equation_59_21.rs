/// Calculates the safety margin with separate technical and behavioral safety factors (Equation 59.21).
///
/// One safety factor is applied to the detection and notification phases, and another
/// to the pre-evacuation and evacuation phases.
///
/// The handbook prints the notification term as t_a in Equations 59.18 to 59.21 without
/// defining it. It is taken here to be the notification phase, t_n in Equation 59.1.
///
/// # Arguments
///
/// * `aset` - Available safe egress time (time units)
/// * `e_1` - Safety factor for the detection and notification phases (dimensionless)
/// * `t_d` - Time from fire ignition to detection, i.e. the detection phase (time units)
/// * `t_a` - Time from detection to notification of occupants, i.e. the notification phase (time units)
/// * `e_2` - Safety factor for the pre-evacuation and evacuation phases (dimensionless)
/// * `t_pe` - Time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
/// * `t_e_mod` - Modeled estimate of the time from the start of purposive evacuation movement until safety is reached (time units)
///
/// # Returns
///
/// Safety margin between ASET and the factored RSET (time units)
pub fn safety_margin(
    aset: f64,
    e_1: f64,
    t_d: f64,
    t_a: f64,
    e_2: f64,
    t_pe: f64,
    t_e_mod: f64,
) -> f64 {
    aset - (e_1 * (t_d + t_a) + e_2 * (t_pe + t_e_mod))
}

#[cfg(not(coverage))]
pub fn safety_margin_equation(
    margin: String,
    aset: String,
    e_1: String,
    t_d: String,
    t_a: String,
    e_2: String,
    t_pe: String,
    t_e_mod: String,
) -> String {
    format!(
        "{} = {} - \\left[ {} \\cdot ({} + {}) + {} \\cdot ({} + {}) \\right]",
        margin, aset, e_1, t_d, t_a, e_2, t_pe, t_e_mod
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safety_margin() {
        let result = safety_margin(1000.0, 1.2, 60.0, 30.0, 1.5, 120.0, 300.0);
        assert!((result - 262.0).abs() < 1e-6);
    }
}
