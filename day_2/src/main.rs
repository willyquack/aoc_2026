use std::collections::HashMap;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut program = fs::read_to_string("large.txt")?;

    program = maximize(&program).to_string();

    let mut cur = 'r';
    let mut total_dist = 0;

    for dest in program.chars() {
        total_dist += dist_between_chars(cur, dest);
        cur = dest;
    }

    println!("Total dist: {}", total_dist);

    Ok(())
}

fn maximize(program: &String) -> String {
    let mut counts = HashMap::new();
    for cur in program.chars() {
        let entry = counts.entry(cur).or_insert(0);
        *entry += 1;
    }

    let mut cur = 'r';
    let mut result = String::new();
    while true {
        let mut max_dist = 0;
        let mut max_char = 'z';
        for count in &counts {
            let dist_between = dist_between_chars(cur, *count.0);
            if dist_between > max_dist {
                max_dist = dist_between;
                max_char = *count.0;
            }
        }

        result.push(max_char);
        if let Some(remaining) = counts.get(&max_char) {
            if *remaining == 1 {
                counts.remove(&max_char);
            } else {
                counts.insert(max_char, *remaining - 1);
            }
        }

        if counts.is_empty() {
            break;
        }
    }
    println!("maximized string: {}", result);
    result
}

fn dist_between_chars(cur: char, dest: char) -> i32 {
    let color_map = HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);
    if let (Some(dest_num), Some(cur_num)) = (color_map.get(&dest), color_map.get(&cur)) {
        if *dest_num <= *cur_num {
            return (6 - cur_num) + dest_num;
        } else {
            return dest_num - cur_num;
        }
    } else {
        0
    }
}
