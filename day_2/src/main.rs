use std::collections::HashMap;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let program = fs::read_to_string("large.txt")?;

    let color_map = HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);

    let mut cur = 1;
    let mut total_dist = 0;

    for dest in program.chars() {
        if let Some(dest_num) = color_map.get(&dest) {
            if *dest_num <= cur {
                let dist = (6 - cur) + dest_num;
                total_dist += dist;
            } else {
                let dist = dest_num - cur;
                total_dist += dist;
            }
            cur = *dest_num;
        }
    }

    println!("Total dist: {}", total_dist);

    Ok(())
}
