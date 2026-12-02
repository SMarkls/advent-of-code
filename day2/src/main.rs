use std::{collections::HashMap, error::Error, fs};

fn from_letter(letter: char) -> u32 {
    let value: u32 = match letter {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("incorrect letter: {:?}", letter),
    };
    value
}

fn main() -> Result<(), Box<dyn Error>> {
    let str: String = fs::read_to_string("src/input.txt").unwrap().trim().into();
    let mut prev_value = 0;
    let mut distance: u32 = 0;
    let mut map: HashMap<char, i32> = HashMap::with_capacity(6);
    for letter in str.chars() {
        *map.entry(letter).or_insert(0) += 1;
        let value = from_letter(letter);
        if prev_value < value {
            distance += value - prev_value;
        } else if value == prev_value {
            distance += 6;
        } else {
            distance += 6 - prev_value + value;
        }

        prev_value = value;
    }

    let sum: i32 = map.into_values().sum();
    println!("{}", distance);
    print!("{}", sum * 6 - 5);
    // 6 * r + 5 + 6 * (v-1) + 5 + 6 * (b - 1) + 5 + 6*(g-1) + 5 + 6(y-1) + 5 + 6(o-1) ==
    // -5 + 6 * (r + o + y + g + b + v)
    Ok(())
}
