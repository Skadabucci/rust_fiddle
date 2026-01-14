use itertools::Itertools;
use num_bigint::{BigInt, ToBigInt};
use num_rational::Ratio;
use num_traits::{ToPrimitive, Zero};

fn main() {
    let digits = vec![1, 2, 3, 4, 5, 6, 7, 8, 9];
    let ops = vec!["+", "-", "*", "/", "**", "none"];
    let target_val = 10958;
    let target_ratio = Ratio::from_integer(target_val.to_bigint().unwrap());

    // Toggle .rev() for 9-1
    let sequence = digits;

    println!("Searching for exact matches equaling {}...", target_val);

    let combinations = (0..8).map(|_| ops.iter()).multi_cartesian_product();

    for combo in combinations {
        if let Some(result) = evaluate_rational_pemdas(&sequence, &combo) {
            if result == target_ratio {
                // Now passing the result to the printer for confirmation
                print_match(&sequence, &combo, &result);
            }
        }
    }
}

fn evaluate_rational_pemdas(digits: &[i32], ops: &[&&str]) -> Option<Ratio<BigInt>> {
    // 1. Concatenation Pass ("none")
    let mut values: Vec<Ratio<BigInt>> = Vec::new();
    let mut active_ops: Vec<&str> = Vec::new();
    let mut current_num = digits[0].to_string();

    for i in 0..ops.len() {
        if *ops[i] == "none" {
            current_num.push_str(&digits[i + 1].to_string());
        } else {
            let val = current_num.parse::<BigInt>().ok()?;
            values.push(Ratio::from_integer(val));
            active_ops.push(*ops[i]);
            current_num = digits[i + 1].to_string();
        }
    }
    values.push(Ratio::from_integer(current_num.parse::<BigInt>().ok()?));

    // 2. PEMDAS - Exponents (Left-to-Right)
    let mut i = 0;
    while i < active_ops.len() {
        if active_ops[i] == "**" {
            let base = values[i].clone();
            if !values[i + 1].is_integer() {
                return None;
            }
            let exp = values[i + 1].to_integer().to_u32().filter(|&e| e < 1000)?;

            let new_num = base.numer().pow(exp);
            let new_den = base.denom().pow(exp);
            values[i] = Ratio::new(new_num, new_den);

            values.remove(i + 1);
            active_ops.remove(i);
        } else {
            i += 1;
        }
    }

    // 3. PEMDAS - Multiplication & Division
    let mut i = 0;
    while i < active_ops.len() {
        if active_ops[i] == "*" || active_ops[i] == "/" {
            let a = values[i].clone();
            let b = &values[i + 1];
            if active_ops[i] == "*" {
                values[i] = a * b;
            } else {
                if b.is_zero() {
                    return None;
                }
                values[i] = a / b;
            }
            values.remove(i + 1);
            active_ops.remove(i);
        } else {
            i += 1;
        }
    }

    // 4. PEMDAS - Addition & Subtraction
    let mut total = values[0].clone();
    for (i, op) in active_ops.iter().enumerate() {
        if *op == "+" {
            total += &values[i + 1];
        } else if *op == "-" {
            total -= &values[i + 1];
        }
    }

    Some(total)
}

fn print_match(digits: &[i32], ops: &[&&str], result: &Ratio<BigInt>) {
    let mut s = digits[0].to_string();
    for (i, op) in ops.iter().enumerate() {
        if **op != "none" {
            s.push_str(op);
        }
        s.push_str(&digits[i + 1].to_string());
    }
    // Result is printed as an integer if the denominator is 1
    println!("{} = {}", s, result.to_integer());
}
