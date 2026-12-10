use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let file = File::open("large.txt")?;
    let reader = BufReader::new(file);
    let mut id_map = HashMap::new();
    let mut leaderboard = Vec::<LeaderboardEntry>::new();

    for line in reader.lines() {
        let line = line?; 
        let parsed_num: i32 = line
            .trim()
            .parse()
            .map_err(|e|  io::Error::new(io::ErrorKind::InvalidData, e))?;
        let new_val = id_map.entry(parsed_num).or_default();
        *new_val += 1;
        leaderboard.insert(0, LeaderboardEntry{ num: parsed_num, count: *new_val });
        for i in 0..3 {
            if i == leaderboard.len() {
                break;
            }
            if let (Some(&val1), Some(&val2)) = (leaderboard.get(i), leaderboard.get(i + 1)) {
                if val1.num == val2.num {
                    leaderboard.remove(i + 1);
                }
                if val1.count < val2.count {
                    leaderboard.swap(i, i + 1);
                }
            }
        }
    }


    let prod = leaderboard[0].num * leaderboard[1].num * leaderboard[2].num;
    println!("total: {}", prod);


    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct LeaderboardEntry {
    num: i32,
    count: i32
}