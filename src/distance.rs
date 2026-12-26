#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DistanceMetric {
    L2,
    Dot,
    Cosine,
}

impl DistanceMetric {
    pub fn distance(&self, a: &[f32], b: &[f32]) -> f32 {
        match self {
            DistanceMetric::L2 => l2_squared(a, b),
            DistanceMetric::Dot => -dot_product(a, b),
            DistanceMetric::Cosine => cosine_distance(a, b),
        }
    }
}

fn check_lengths(a: &[f32], b: &[f32]) {
    assert_eq!(
        a.len(),
        b.len(),
        "Los slices deben tener la misma longitud."
    );
}

pub fn l2_squared(a: &[f32], b: &[f32]) -> f32 {
    check_lengths(a, b);

    let mut sum: f32 = 0.0;
    for i in 0..a.len() {
        let resta = a[i] - b[i];
        sum += resta * resta;
    }
    sum
}

pub fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    check_lengths(a, b);

    let mut sum: f32 = 0.0;
    for i in 0..a.len() {
        sum += a[i] * b[i];
    }
    sum
}

pub fn cosine_distance(a: &[f32], b: &[f32]) -> f32 {
    check_lengths(a, b);

    let mut a2: f32 = 0.0;
    let mut b2: f32 = 0.0;
    let mut sum: f32 = 0.0;

    for i in 0..a.len() {
        let e1 = a[i];
        let e2 = b[i];
        a2 += e1 * e1;
        b2 += e2 * e2;
        sum += e1 * e2;
    }

    assert_ne!(a2, 0.0, "Los slices no pueden ser vectores nulos");
    assert_ne!(b2, 0.0, "Los slices no pueden ser vectores nulos");

    a2 = a2.sqrt();
    b2 = b2.sqrt();

    1.0 - sum / (a2 * b2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_l2_squared() {
        let v1 = [3.0, -5.0, -2.0];
        let v2 = [1.0, -2.0, 4.0];
        let result = l2_squared(&v1, &v2);
        assert!((result - 49.0).abs() < 1e-6);
    }

    #[test]
    fn test_dot_product() {
        let v1 = [8.0, -5.0, -3.0];
        let v2 = [2.0, -4.0, 7.0];
        let result = dot_product(&v1, &v2);
        assert!((result - 15.0).abs() < 1e-6);
    }

    #[test]
    fn test_cosine_distance() {
        assert!((cosine_distance(&[3.0, 4.0, 0.0], &[4.0, 3.0, 0.0]) - 0.04).abs() < 1e-6);
        assert!(cosine_distance(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0]).abs() < 1e-6);
        assert!((cosine_distance(&[1.0, 0.0, 0.0], &[0.0, 1.0, 0.0]) - 1.0).abs() < 1e-6);
        assert!((cosine_distance(&[1.0, 2.0, 3.0], &[-1.0, -2.0, -3.0]) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_distance_metric() {
        let a = [3.0, 4.0, 0.0];
        let b = [4.0, 3.0, 0.0];

        assert!((DistanceMetric::L2.distance(&a, &b) - 2.0).abs() < 1e-6);
        assert!((DistanceMetric::Dot.distance(&a, &b) - (-24.0)).abs() < 1e-6);
        assert!((DistanceMetric::Cosine.distance(&a, &b) - 0.04).abs() < 1e-6);
    }

    #[test]
    #[should_panic]
    fn test_mismatched_lengths() {
        check_lengths(&[1.0, 2.0], &[1.0]);
    }

    #[test]
    #[should_panic]
    fn test_divide_by_zero() {
        cosine_distance(&[0.0, 0.0, 0.0], &[0.0, 0.0, 0.0]);
    }
}
