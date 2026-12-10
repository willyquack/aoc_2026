use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let file = File::open("large.txt")?;
    let reader = BufReader::new(file);
    let mut id_map = HashMap::new();
    let mut leaderboard = Vec::<(i32, i32)>::new();

    for line in reader.lines() {
        let line = line?; 
        let parsed_num: i32 = line
            .trim()
            .parse()
            .map_err(|e|  io::Error::new(io::ErrorKind::InvalidData, e))?;
        let entry = id_map.entry(parsed_num);
        let new_val = entry.or_insert(0);
        *new_val += 1;
        leaderboard.insert(0, (parsed_num, *new_val));
        for i in 0..3 {
            if i == leaderboard.len() {
                break;
            }
            if let (Some(&val1), Some(&val2)) = (leaderboard.get(i), leaderboard.get(i + 1)) {
                if val1.0 == val2.0 {
                    leaderboard.remove(i + 1);
                }
                if val1.1 < val2.1 {
                    leaderboard.swap(i, i + 1);
                }
            }
        }
    }


    let prod = leaderboard[0].0 * leaderboard[1].0 * leaderboard[2].0;
    println!("total: {}", prod);


    Ok(())
}
