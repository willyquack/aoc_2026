use core::panic;
use std::fs;
use std::collections::VecDeque;
use std::collections::HashSet;

fn main() -> Result<(), Box<dyn std::error::Error>>{
    let input = fs::read_to_string("large.txt")?;

    let mut options = Vec::new();
    for option in input.split(' ') {
        options.push(trim_first_and_last(option));
    }

    let mut nodeQueue = VecDeque::new();

    let head: Node = Node {
        depth: 0,
        value: 0
    };

    nodeQueue.push_back(head);

    let mut results: HashSet<i32> = HashSet::new();
    let mut cur_depth = 0;

    while let Some(cur) = nodeQueue.pop_front() {
        if cur.depth > cur_depth {
            println!("depth: {}, queue length: {}", cur_depth, nodeQueue.len());
            cur_depth = cur.depth;
        }
        if cur.value > 9999 || results.contains(&cur.value) { 
            continue;
        }

        results.insert(cur.value); 

        nodeQueue.extend(options.iter().map(|opt| Node {
            depth: cur.depth + 1,
            value: do_option_on_val(opt, cur.value)
        }));
    }

    let sum: i32 = results.iter().sum();

    println!("Sum: {}", sum);

    Ok(())
}

fn do_option_on_val(opt: &str, val: i32) -> i32 {
    let mut mut_opt = opt.to_string();
    let mut val_str = val.to_string();
    if opt == "bksp" {
        val_str.pop();
        if val_str.is_empty() {
            return 0;
        }
        return val_str.parse::<i32>().unwrap();
    }
    if opt == "oct" {
        return to_oct(val);
    }
    if opt.contains("->") {
        let split: Vec<&str> = opt.split("->").collect();
        return val_str.replace(split[0], split[1]).parse().unwrap();
    }
    if opt.contains("/") {
        mut_opt.remove(0);
        let divisor = mut_opt.parse::<i32>().unwrap();
        return val / divisor;
    }
    if opt.contains("*") {
        mut_opt.remove(0);
        let divisor = mut_opt.parse::<i32>().unwrap_or_else(|e| panic!("couldn't parse {:?}: {}", val_str, e));
        return val * divisor;
    }
    val_str.push_str(opt);
    val_str.parse::<i32>().unwrap()
}

fn to_oct(mut val: i32) -> i32 {
    let mut remainder = 0;
    let mut ret = String::from("");
    loop {
        remainder = val % 8;
        val = val / 8;

        ret.insert(0, remainder.to_string().pop().unwrap());
        if val == 0 {
            return ret.parse().unwrap();
        }
    }
}

fn trim_first_and_last(s: &str) -> &str {
    let mut chars = s.chars();
    chars.next();
    chars.next_back();
    chars.as_str()
}

struct Node {
    depth: i32,
    value: i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oct() {
        assert_eq!(to_oct(2), 2);
        assert_eq!(to_oct(9), 11);
        assert_eq!(to_oct(500), 764);
        assert_eq!(to_oct(5023), 11637);
        assert_eq!(to_oct(8), 10);
    }

    #[test]
    fn test_parse() {
        assert_eq!("09".parse::<i32>().unwrap(), 9);
    }
}
