use regex::Regex;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("large.txt")?;
    let reader = BufReader::new(file);
    let mut locations = HashMap::<String, Location>::new();

    const TARGET: &str = "SHOVEL";

    for line in reader.lines() {
        let line = line?;
        let location = parse_location(&line).unwrap();
        locations.insert(location.id.clone(), location);
    }

    let mut shovel_found = false;
    let keys: Vec<String> = locations.keys().cloned().collect();

    while !shovel_found {
        for key in &keys {
            let location = locations.get(key).unwrap();
            if key == TARGET && is_found(location) {
                shovel_found = true;
                break;
            }
            if is_found(location) {
                continue;
            }

            if location.clue.clue_type == Type::DistanceFrom {
                if let Some(from_node) = locations.get(&location.clue.from) {
                    if !is_found(from_node) {
                        continue;
                    }

                    let x = from_node.x + location.clue.x;
                    let y = from_node.y + location.clue.y;
                    let location = locations.get_mut(key).unwrap();

                    location.x = x;
                    location.y = y;
                    println!("Found coordinates ({}, {}) for node {}", x, y, key);
                } else {
                    continue;
                }
            }

            let location = locations.get(key).unwrap();
            if location.clue.clue_type == Type::Between {
                if let (Some(between_1_node), Some(between_2_node)) = (
                    locations.get(&location.clue.between1),
                    locations.get(&location.clue.between2),
                ) {
                    if !is_found(between_1_node) || !is_found(between_2_node) {
                        continue;
                    }

                    let x = between_1_node.x.midpoint(between_2_node.x);
                    let y = between_1_node.y.midpoint(between_2_node.y);

                    let location = locations.get_mut(key).unwrap();
                    location.x = x;
                    location.y = y;
                    println!("Found coordinates ({}, {}) for node {}", x, y, key);
                }
            }
        }
    }

    let shovel = locations.get(TARGET).unwrap();
    println!("Shovel is at ({}, {})", shovel.x, shovel.y);

    Ok(())
}

fn parse_location(location_str: &str) -> Option<Location> {
    let re = Regex::new(r"(?<id>\w+) is (((at )?(?<x>(\+|-)?\d+),(?<y>(\+|-)?\d+))( from (?<from_id>\w+))?|between (?<between_1>\w+) and (?<between_2>\w+))").unwrap();
    re.captures(location_str).map(|caps| {
        let id = &caps["id"];
        let x: i32 = caps
            .name("x")
            .map(|m| m.as_str().parse().unwrap())
            .unwrap_or(0);
        let y: i32 = caps
            .name("y")
            .map(|m| m.as_str().parse().unwrap())
            .unwrap_or(0);
        let from = caps.name("from_id").map(|m| m.as_str()).unwrap_or_default();
        let between_1 = caps
            .name("between_1")
            .map(|m| m.as_str())
            .unwrap_or_default();
        let between_2 = caps
            .name("between_2")
            .map(|m| m.as_str())
            .unwrap_or_default();

        let mut clue_type = Type::Exact;
        if between_1 != "" {
            clue_type = Type::Between;
        } else if from != "" {
            clue_type = Type::DistanceFrom;
        }

        // println!(
        //     "Node {} has x: {}, y: {}, from: {}, between1: {}, between2: {}",
        //     id, x, y, from, between_1, between_2
        // );

        return Location {
            id: id.to_string(),
            x: if clue_type == Type::Exact { x } else { 0 },
            y: if clue_type == Type::Exact { y } else { 0 },
            clue: Clue {
                clue_type: clue_type,
                x: x,
                y: y,
                between1: between_1.to_string(),
                between2: between_2.to_string(),
                from: from.to_string(),
            },
        };
    })
}

fn is_found(location: &Location) -> bool {
    return location.x != 0 && location.y != 0;
}

struct Location {
    id: String,
    clue: Clue,
    x: i32,
    y: i32,
}

struct Clue {
    clue_type: Type,
    x: i32,
    y: i32,
    between1: String,
    between2: String,
    from: String,
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Type {
    DistanceFrom,
    Exact,
    Between,
}
