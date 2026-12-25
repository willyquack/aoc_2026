use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("large.txt")?;
    let reader = BufReader::new(file);
    let mut connections = Vec::new();

    for line in reader.lines() {
        let line = line?;
        connections.push(line);
    }

    find_center(connections);

    Ok(())
}

fn find_center(connections: Vec<String>) -> String {
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::<&str, Vec<&str>>::new();
    for connection in &connections {
        let split: Vec<&str> = connection.split("-").collect();
        let edges: Vec<&str> = split[1].split(",").collect();
        for edge in edges {
            graph.entry(split[0]).or_insert(Vec::new()).push(edge);
            graph.entry(edge).or_insert(Vec::new()).push(split[0]);
        }
    }

    let corner = graph.iter().find(|e| e.1.len() == 2).unwrap();

    let mut cur = *corner.0;
    let mut visited: Vec<&str> = Vec::new();
    let mut length_of_side = 1;
    loop {
        let cur_connections = graph.get(cur).unwrap();
        visited.push(cur);
        cur = find_next_on_edge(&cur_connections, &mut visited, &graph);
        length_of_side += 1;
        if cur == "" {
            break;
        }
    }

    let halfway = (length_of_side + 1) / 2;

    cur = *corner.0;
    let mut visited_middle = Vec::new();
    visited_middle.push(cur);
    for _ in 0..(halfway - 1) {
        let cur_connections = graph.get(cur).unwrap();
        cur = find_next_on_edge(&cur_connections, &mut visited_middle, &graph);
        visited_middle.push(cur);
    }

    for _ in 0..(halfway - 1) {
        let cur_connections = graph.get(cur).unwrap();
        visited.push(cur);
        cur = find_next_towards_center(cur_connections, &mut visited, &graph);
    }

    println!("Center node: {}", cur);

    String::from("")
}

fn find_next_on_edge<'a>(connections: &Vec<&'a str>, visited: &mut Vec<&'a str>, graph: &HashMap<&str, Vec<&str>>) -> &'a str {
    for candidate in connections {
        let c_node_connections = graph.get(*candidate).unwrap();
        if c_node_connections.len() == 3 && !visited.contains(candidate) {
            return candidate;
        }
        if c_node_connections.len() == 2 && !visited.contains(candidate) {
            visited.push(candidate);
            return "";
        }
    }
    ""
}

fn find_next_towards_center<'a>(connections: &Vec<&'a str>, visited: &mut Vec<&'a str>, graph: &HashMap<&str, Vec<&'a str>>) -> &'a str {
    let mut to_return = "";
    for candidate in connections {
        let c_node_connections = graph.get(*candidate).unwrap();
        let mut num_visited = 0;
        for node_connection in c_node_connections {
            if visited.contains(&node_connection) { num_visited += 1; }
        }
        visited.push(candidate);
        if num_visited == 1 {
            to_return = *candidate;
        }
    }
    to_return
}


