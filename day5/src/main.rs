#[derive(Copy, Clone)]
enum Instruction {
    Append(u16),
    Multiply(u16),
    Divide(u16),
    Replace((u16, u16)),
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
            Some(4268u16),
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

fn sum_possible_instructions(instructions: Vec<Instruction>) -> u16 {
    let mut possible_combinations = Vec::new();
    for i in &instructions {
        for j in &instructions {
            for k in &instructions {
                possible_combinations.push([*i, *j, *k]);
            }
        }
    }
    let mut unique_results = Vec::new();
    for instructions in possible_combinations {
        let result = run_machine(instructions);
        if !unique_results.contains(&result) {
            unique_results.push(result)
        }
    }
    println!("Acquired unique results: {unique_results:?}");
    unique_results.iter().sum()
}

fn run_machine(instructions: [Instruction; 3]) -> u16 {
    let mut input = 0;
    for instruction in instructions {
        input = match instruction {
            Instruction::Append(n) => append(input, n),
            Instruction::Multiply(n) => multiply(input, n),
            Instruction::Divide(n) => divide(input, n),
            Instruction::Replace((a, b)) => replace(input, a, b),
            Instruction::Oct => oct(input),
            Instruction::Bksp => bksp(input),
        }
    }
    input
}

fn append(input: u16, val: u16) -> u16 {
    input * 10 + val
}
fn multiply(input: u16, val: u16) -> u16 {
    input * val
}
fn divide(input: u16, val: u16) -> u16 {
    input / val
}
fn replace(input: u16, val0: u16, val1: u16) -> u16 {
    input
        .to_string()
        .replace(&val0.to_string(), &val1.to_string())
        .parse()
        .unwrap()
}
fn oct(input: u16) -> u16 {
    let octal = format!("{input:o}");
    octal.parse().unwrap()
}
fn bksp(input: u16) -> u16 {
    input / 10
}
