/// Calculates the actual evacuation movement time from the modeled time (Equation 59.17).
///
/// The modeling error accounts for factors excluded from the model that prolong
/// evacuation. The handbook states that it is greater than 1 in reality.
///
/// # Arguments
///
/// * `t_e_mod` - Modeled estimate of the time from the start of purposive evacuation movement until safety is reached (time units)
/// * `e` - Modeling error (dimensionless)
///
/// # Returns
///
/// Actual time from the start of purposive evacuation movement until safety is reached (time units)
pub fn actual_evacuation_time(t_e_mod: f64, e: f64) -> f64 {
    t_e_mod * e
}

#[cfg(not(coverage))]
pub fn actual_evacuation_time_equation(t_e_act: String, t_e_mod: String, e: String) -> String {
    format!("{} = {} \\cdot {}", t_e_act, t_e_mod, e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_actual_evacuation_time() {
        let result = actual_evacuation_time(300.0, 1.5);
        assert!((result - 450.0).abs() < 1e-6);
    }
}
