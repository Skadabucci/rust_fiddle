const MONTHS: [(&str, u32); 12] = [
    ("January", 31),
    ("February", 28),
    ("March", 31),
    ("April", 30),
    ("May", 31),
    ("June", 30),
    ("July", 31),
    ("August", 31),
    ("September", 30),
    ("October", 31),
    ("November", 30),
    ("December", 31),
];

const GIRLS: [&str; 3] = ["Brooklyn", "Reygan", "Rowyn"];

pub fn bar() {
    let mut month_of_year = 0;
    let mut girl_counter: [u32; 3] = [0; 3];
    for (month, days) in MONTHS {
        month_of_year += 1;
        for day in 1..=days {
            let day_month_integer: u32 = format!("{:02}{:02}", day, month_of_year).parse().unwrap();
            let slice = day_month_integer as usize % GIRLS.len();
            println!(
                "{:<10} {:<5} => {}",
                month,
                format!("{:02}", day),
                GIRLS[slice]
            );
            girl_counter[slice] += 1;
        }
    }
    println!("\nSummary:");
    for (girl, count) in GIRLS.iter().zip(girl_counter) {
        println!("{}: {}", girl, count);
    }
}
