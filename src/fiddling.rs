use num_bigint::BigUint;
use num_traits::One;

pub fn fib(n: usize) -> BigUint {
    let mut f0 = BigUint::ZERO;
    let mut f1 = BigUint::one();
    for _ in 0..n {
        let f2 = f0 + &f1;
        f0 = f1;
        f1 = f2;
    }
    f0
}

pub fn fib_non_recursive(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    if n == 1 {
        return 1;
    }

    let mut a: u128 = 0;
    let mut b: u128 = 1;

    for _ in 2..=n {
        let (c, overflowed): (u128, bool) = a.overflowing_add(b);
        if overflowed {
            println!("Overflow Occured for number {}", n);
            panic!("Overflow Occured")
        }
        a = b;
        b = c;
    }
    b
}

pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    (celsius * 9.0) / 5.0 + 32.0
}

pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

pub fn round_to_precision(precision: f64, value: f64) -> f64 {
    (value * precision).round() / precision
}

pub mod foo {
    pub fn printfoo(x: u32) {
        println!("{}", x);
    }
}

pub mod bar {
    pub fn printfoo(x: u32, y: u32) {
        println!("{} {}", x, y);
    }
}

// a unit test for fib
#[cfg(test)]
mod test_temp_conversions {
    use super::*;
    #[test]
    fn test_temp_conversions() {
        // Helper for approximate float comparison to avoid precision issues
        let approx_eq = |a: f64, b: f64| (a - b).abs() < f64::EPSILON * 100.0;
        println!("{} == {}", fahrenheit_to_celsius(32.0), 0.0);
        assert!(approx_eq(fahrenheit_to_celsius(32.0), 0.0));

        println!("{} == {}", fahrenheit_to_celsius(212.0), 100.0);
        assert!(approx_eq(fahrenheit_to_celsius(212.0), 100.0));

        println!("{} == {}", celsius_to_fahrenheit(0.0), 32.0);
        assert!(approx_eq(celsius_to_fahrenheit(0.0), 32.0));

        println!("{} == {}", celsius_to_fahrenheit(100.0), 212.0);
        assert!(approx_eq(celsius_to_fahrenheit(100.0), 212.0));
    }
}

mod test_fib {
    use super::*;
    #[test]
    fn test_fib() {
        assert_eq!(fib(0), BigUint::ZERO);
        assert_eq!(fib(1), BigUint::one());
        assert_eq!(fib(2), BigUint::from(1u64));
        assert_eq!(fib(3), BigUint::from(2u64));
        assert_eq!(fib(10), BigUint::from(55u64));
        assert_eq!(fib(20), BigUint::from(6765u64));
        assert_eq!(fib(30), BigUint::from(832040u64));
    }

    #[test]
    fn test_fib_non_recursive() {
        assert_eq!(fib_non_recursive(0), 0);
        assert_eq!(fib_non_recursive(1), 1);
        assert_eq!(fib_non_recursive(2), 1);
        assert_eq!(fib_non_recursive(3), 2);
        assert_eq!(fib_non_recursive(20), 6765);
    }
}
