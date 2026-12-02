use std::{collections::HashMap, error::Error, fs};

fn insert_or_ignore_most(key: u32, value: u32, arr: &mut [Option<(u32, u32)>]) {
    let pos = arr.iter().position(|slot| match slot {
        None => true,
        Some((_, count)) => value > *count,
    });

    if let Some(pos) = pos {
        insert_and_move(key, value, &mut arr[pos..]);
    }
}

fn insert_or_ignore_least(key: u32, value: u32, arr: &mut [Option<(u32, u32)>]) {
    let pos = arr.iter().position(|slot| match slot {
        None => true,
        Some((_, count)) => value < *count,
    });

    if let Some(pos) = pos {
        insert_and_move(key, value, &mut arr[pos..]);
    }
}

fn insert_and_move(key: u32, value: u32, slice: &mut [Option<(u32, u32)>]) {
    for i in (1..slice.len()).rev() {
        slice[i] = slice[i - 1];
    }

    slice[0] = Some((key, value));
}

fn main() -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string("src/input.txt")?;
    let mut most_common: [Option<(u32, u32)>; 3] = [None; 3];
    let mut most_least: [Option<(u32, u32)>; 3] = [None; 3];
    let mut map = HashMap::<u32, u32>::new();
    content.split_whitespace().for_each(|element| {
        let identifier = element.parse::<u32>().unwrap();
        let counter = map.entry(identifier).or_insert(0);
        *counter += 1;
    });
    map.iter().for_each(|pair| {
        let count = pair.1;
        let value = pair.0;
        insert_or_ignore_most(*value, *count, &mut most_common);
        insert_or_ignore_least(*value, *count, &mut most_least);
    });
    let mut prod: u32 = 1;
    most_common.iter().for_each(|e| prod *= e.unwrap().0);
    println!("Most common: {}", prod);
    prod = 1;
    most_least.iter().for_each(|e| prod *= e.unwrap().0);
    println!("Least common: {}", prod);
    Ok(())
}
