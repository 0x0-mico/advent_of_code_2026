use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

const SOLUTIONS: [[&str; 2]; 7] = [
    ["rgbrgbrgbr", "rgb"],
    ["?rv", "vr"],
    ["o??v???y", "ovyvo"],
    ["??bg?v??", "bvbg"],
    ["??b?????", "b"],
    ["???", "r"],
    [
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        "rrovbrgogryybvro",
    ],
];

fn main() -> Result<(), Box<dyn Error>> {
    let mut reader = BufReader::new(File::open("input.txt")?);
    let mut buf = String::new();

    for (i, solution) in SOLUTIONS.iter().enumerate() {
        let barcode = solution[0];
        let our_solution = least_instructions(solution[0].to_string());
        let len = our_solution.len();
        println!(
            "Puzzle {i}, barcode: {barcode}, our solution: {our_solution} len {len}, proposed solution: {} len {}",
            solution[1],
            solution[1].len()
        );
        assert!(len == solution[1].len(), "Our solution does not match.");
    }

    let mut barcode = "".to_string();
    loop {
        buf.clear();
        let bytes_read = reader.read_line(&mut buf)?;
        if bytes_read == 0 {
            break;
        }
        let line = buf.trim_end_matches(['\n', '\r']);
        barcode += line.trim();
    }
    println!("barcode len: {}", barcode.len());
    let solution = least_instructions(barcode);
    println!("Total count: {}", solution.len());
    Ok(())
}

fn least_instructions(barcode: String) -> String {
    let mut began_eval = false;
    let mut set = vec![];
    for char in barcode.chars() {
        if char != '?' && !set.contains(&char) {
            set.push(char)
        }
    }
    if set.is_empty() {
        return "r".to_string();
    } else if set.len() == 1 {
        return set[0].to_string();
    }

    for (i, c) in barcode.char_indices() {
        if c == '?' && !began_eval {
            continue;
        } else {
            if !began_eval {
                began_eval = true;
            }
            let pattern = &barcode[0..(i + 1)];
            if pattern.len() >= set.len() && pattern_match(pattern.to_string(), barcode.clone()) {
                return pattern.to_string();
            }
        }
    }
    "r".to_string()
}

fn pattern_match(pattern: String, barcode: String) -> bool {
    let long_pattern = pattern.repeat((barcode.len() / pattern.len()) + 1);
    let long_pattern = &long_pattern[0..barcode.len()];
    for (p, b) in long_pattern.chars().zip(barcode.chars()) {
        if p.ne(&'?') && b.ne(&'?') && p.ne(&b) {
            return false;
        }
    }
    true
}
