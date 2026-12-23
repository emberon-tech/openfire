/// Calculates pedestrian travel speed along a path (Equation 59.5).
///
/// The linear relationship applies for population densities between 0.54 and 3.8 persons/m²
/// (0.05 and 0.35 persons/ft²). Below this range, individuals move at their own pace; above
/// it, the handbook assumes no movement. The function does not enforce these limits.
///
/// # Arguments
///
/// * `k` - Speed constant from Table 59.2 (units depend on unit system)
/// * `a` - Unit conversion constant (0.266 for SI, 2.86 for imperial)
/// * `d` - Population density in persons per unit area
///
/// # Returns
///
/// Speed S along the line of travel
pub fn travel_speed(k: f64, a: f64, d: f64) -> f64 {
    k - a * k * d
}

#[cfg(not(coverage))]
pub fn travel_speed_equation(s: String, k: String, a: String, d: String) -> String {
    format!("{} = {} - {} \\cdot {} \\cdot {}", s, k, a, k, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_travel_speed_generic() {
        let result = travel_speed(1.4, 0.266, 0.7);
        assert!((result - 1.13932).abs() < 1e-6);
    }

    #[test]
    fn test_travel_speed_handbook_stair() {
        // Handbook Example 1: 7/11 stair at 1.5 persons/m2 gives 0.65 m/s
        let result = travel_speed(1.08, 0.266, 1.5);
        assert!((result - 0.65).abs() < 0.005);
    }

    #[test]
    fn test_travel_speed_handbook_corridor_imperial() {
        // Handbook second-order example, step 3: 177 ft/min
        let result = travel_speed(275.0, 2.86, 0.125);
        assert!((result - 177.0).abs() < 0.5);
    }
}
