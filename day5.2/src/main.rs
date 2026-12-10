use std::collections::HashSet;

#[derive(Copy, Clone)]
enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace((u32, u32)),
    Oct,
    Bksp,
}

fn main() {
    let solutions = vec![
        // [9] [*9] [/2] [1->9] [oct] [bksp]
        (
            vec![
                Instruction::Append(9),
                Instruction::Multiply(9),
                Instruction::Divide(2),
                Instruction::Replace((1, 9)),
                Instruction::Oct,
                Instruction::Bksp,
            ],
            Some(35332647u32),
        ),
        // [oct] [0->7] [1->9] [bksp] [*9] [/2] [4] [9] [*8]
        (
            vec![
                Instruction::Oct,
                Instruction::Replace((0, 7)),
                Instruction::Replace((1, 9)),
                Instruction::Bksp,
                Instruction::Multiply(9),
                Instruction::Divide(2),
                Instruction::Append(4),
                Instruction::Append(9),
                Instruction::Multiply(8),
            ],
            None,
        ),
    ];

    for (instructions, solution) in solutions {
        let sum = sum_possible_instructions(instructions);
        if let Some(solution) = solution {
            assert!(
                sum == solution,
                "Our solution {sum} differs from the given solution: {solution}",
            );
        } else {
            println!("Our solution: {sum}");
        }
    }
}

fn sum_possible_instructions(instructions: Vec<Instruction>) -> u32 {
    let mut checked_inputs = HashSet::new();
    let mut unchecked_inputs = vec![0];
    while !unchecked_inputs.is_empty() {
        let mut check_next = Vec::new();
        for input in unchecked_inputs {
            checked_inputs.insert(input);
            let outputs = run_machine(input, &instructions);
            for output in outputs {
                if !checked_inputs.contains(&output) {
                    check_next.push(output);
                }
            }
        }
        unchecked_inputs = check_next;
    }
    println!("Checked these many inputs: {}", checked_inputs.len());
    checked_inputs.iter().sum()
}

fn run_machine(input: u32, instructions: &Vec<Instruction>) -> Vec<u32> {
    let mut unique_outputs = Vec::new();
    for instruction in instructions {
        let output = match instruction {
            Instruction::Append(n) => append(input, *n),
            Instruction::Multiply(n) => multiply(input, *n),
            Instruction::Divide(n) => divide(input, *n),
            Instruction::Replace((a, b)) => replace(input, *a, *b),
            Instruction::Oct => oct(input),
            Instruction::Bksp => bksp(input),
        };
        if !unique_outputs.contains(&output) && output < 10000 {
            unique_outputs.push(output);
        }
    }
    unique_outputs
}

fn append(input: u32, val: u32) -> u32 {
    input * 10 + val
}
fn multiply(input: u32, val: u32) -> u32 {
    input * val
}
fn divide(input: u32, val: u32) -> u32 {
    input / val
}
fn replace(input: u32, val0: u32, val1: u32) -> u32 {
    input
        .to_string()
        .replace(&val0.to_string(), &val1.to_string())
        .parse()
        .unwrap()
}
fn oct(input: u32) -> u32 {
    let octal = format!("{input:o}");
    octal.parse().unwrap()
}
fn bksp(input: u32) -> u32 {
    input / 10
}
