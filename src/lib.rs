//! RustMathX
//!
//! A lightweight mathematical utility library for Rust.

/// Adds two numbers.
pub fn add(a: f64, b: f64) -> f64 {
    a + b
}

/// Subtracts two numbers.
pub fn subtract(a: f64, b: f64) -> f64 {
    a - b
}

/// Multiplies two numbers.
pub fn multiply(a: f64, b: f64) -> f64 {
    a * b
}

/// Divides two numbers.
pub fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 { None } else { Some(a / b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(10.0, 20.0), 30.0);
    }

    #[test]
    fn test_subtract() {
        assert_eq!(subtract(20.0, 10.0), 10.0);
    }

    #[test]
    fn test_multiply() {
        assert_eq!(multiply(5.0, 4.0), 20.0);
    }

    #[test]
    fn test_divide() {
        assert_eq!(divide(20.0, 4.0), Some(5.0));
    }

    #[test]
    fn test_divide_by_zero() {
        assert_eq!(divide(10.0, 0.0), None);
    }
}
