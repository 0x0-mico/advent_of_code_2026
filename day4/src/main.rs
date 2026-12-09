use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

const SOLUTIONS: [[&str; 2]; 6] = [
    ["rgbrgbrgbr", "rgb"],
    ["?rv", "vr"],
    ["o??v???y", "ovyvo"],
    ["??bg?v??", "bvbg"],
    ["??b?????", "b"],
    ["???", "r"],
];

fn main() -> Result<(), Box<dyn Error>> {
    let mut reader = BufReader::new(File::open("input.txt")?);
    let mut buf = String::new();

    for (i, solution) in SOLUTIONS.iter().enumerate() {
        let barcode = solution[0];
        let our_solution = least_instructions(solution[0]);
        let len = our_solution.len();
        println!(
            "Puzzle {i}, barcode: {barcode}, our solution: {our_solution} len {len}, proposed solution: {} len {}",
            solution[1],
            solution[1].len()
        );
        assert!(len == solution[1].len(), "Our solution does not match.");
    }

    let mut counter = 0;
    loop {
        buf.clear();
        let bytes_read = reader.read_line(&mut buf)?;
        if bytes_read == 0 {
            break;
        }
        let line = buf.trim_end_matches(['\n', '\r']);
        let barcode = line.trim();
        let solution = least_instructions(barcode);
        counter += solution.len();
    }

    println!("Total count: {counter}");
    Ok(())
}

fn least_instructions(barcode: &str) -> String {
    let mut set = vec![];
    let mut all_parts_known = true;
    for char in barcode.chars() {
        if char != '?' && !set.contains(&char) {
            set.push(char);
        } else if char == '?' {
            all_parts_known = false;
        }
    }
    if set.is_empty() {
        "r".to_string()
    } else if all_parts_known {
        find_shortest_unique_pattern(barcode.to_string(), &set)
    } else {
        let all_permutations = create_all_permutations(&set, barcode.to_string());
        let mut least: Option<String> = None;
        for permutation in all_permutations {
            let shortest = find_shortest_unique_pattern(permutation, &set);
            if let Some(ref least) = least
                && least.len() <= shortest.len()
            {
                continue;
            }
            least = Some(shortest);
        }
        least.unwrap()
    }
}

fn find_shortest_unique_pattern(barcode: String, set: &Vec<char>) -> String {
    'main: for length in set.len()..barcode.len() {
        let substring = &barcode[0..length];
        for char in set {
            if !substring.contains(&char.to_string()) {
                continue 'main;
            }
        }
        let pattern = substring.repeat((barcode.len() / substring.len()) + 1);
        if pattern.starts_with(&barcode) {
            return substring.to_string();
        }
    }
    barcode
}

fn create_all_permutations(set: &Vec<char>, barcode: String) -> Vec<String> {
    let mut templates = vec![barcode.clone()];
    for (i, template_char) in barcode.chars().enumerate() {
        if template_char == '?' {
            let mut new_templates = vec![];
            for template in templates {
                for set_char in set {
                    let mut new_template = template.clone();
                    new_template.replace_range(i..(i + 1), &set_char.to_string());
                    new_templates.push(new_template);
                }
            }
            templates = new_templates;
        }
    }
    templates
}
