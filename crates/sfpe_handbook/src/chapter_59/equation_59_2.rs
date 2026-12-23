/// Calculates the escape phase time (Equation 59.2).
///
/// The escape phase combines the pre-evacuation and evacuation phases of the RSET.
///
/// # Arguments
///
/// * `t_pe` - Time from notification until evacuation commences, i.e. the pre-evacuation phase (time units)
/// * `t_e` - Time from the start of purposive evacuation movement until safety is reached, i.e. the evacuation phase (time units)
///
/// # Returns
///
/// Time of the escape phase (time units)
pub fn escape_time(t_pe: f64, t_e: f64) -> f64 {
    t_pe + t_e
}

#[cfg(not(coverage))]
pub fn escape_time_equation(t_esc: String, t_pe: String, t_e: String) -> String {
    format!("{} = {} + {}", t_esc, t_pe, t_e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_time() {
        // Scenario 1 of the handbook office example: 1 + 25.3 = 26.3 min
        let result = escape_time(1.0, 25.3);
        assert!((result - 26.3).abs() < 1e-6);
    }
}
