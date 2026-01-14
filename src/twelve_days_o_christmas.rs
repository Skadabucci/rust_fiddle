struct DayOfChristmas {
    day: &'static str,
    gift: &'static str,
    val: u32,
}

impl DayOfChristmas {
    const fn new(day: &'static str, gift: &'static str, val: u32) -> Self {
        Self { day, gift, val }
    }
}

const DAYS_OF_CHRISTMAS: [DayOfChristmas; 12] = [
    DayOfChristmas::new("first", "A partridge in a pear tree\n", 1),
    DayOfChristmas::new("second", "Two turtle doves\n", 2),
    DayOfChristmas::new("third", "Three french hens\n", 3),
    DayOfChristmas::new("fourth", "Four calling birds\n", 4),
    DayOfChristmas::new("fifth", "Five golden rings\n", 5),
    DayOfChristmas::new("sixth", "Six geese a-laying\n", 6),
    DayOfChristmas::new("seventh", "Seven swans a-swimming\n", 7),
    DayOfChristmas::new("eighth", "Eight maids a-milking\n", 8),
    DayOfChristmas::new("ninth", "Nine ladies dancing\n", 9),
    DayOfChristmas::new("tenth", "Ten lords a-leaping\n", 10),
    DayOfChristmas::new("eleventh", "Eleven pipers piping\n", 11),
    DayOfChristmas::new("twelfth", "Twelve drummers drumming\n", 12),
];

pub fn print_twelve_days() {
    let mut song: String = String::from("");
    for day_of_christmas in DAYS_OF_CHRISTMAS.iter() {
        song = format!(
            "{}On the {} day of Christmas my true love sent to me\n",
            song, day_of_christmas.day
        );
        for i in (0..day_of_christmas.val).rev() {
            if i == 0 && day_of_christmas.val != 1 {
                song += format!("And {}", DAYS_OF_CHRISTMAS[i as usize].gift)
                    .to_lowercase()
                    .as_str();
            } else {
                song += DAYS_OF_CHRISTMAS[i as usize].gift;
            }
        }
        song += "\n";
    }
    println!("{}", song);
}
