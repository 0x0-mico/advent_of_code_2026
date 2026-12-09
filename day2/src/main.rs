fn main() {
    let test1 = ("rybryb", Some("rrbbyy"), Some(32));
    let test2 = ("vrvbvg", Some("rvvvbg"), Some(33));
    let test3 = ("groovyyoyo", None, Some(55));
    let test4 = ("roygbvroygbvroygbv", None, Some(103));
    let test5 = (
        "roggyrgyoyvyyrvyrgovrrvrgorgvrrygroyyorvgryggvrygoryoyygovrorvrvgrorgygyrvryoroorryryrgrrorvrrgrgrrvrrvgvggryoyoyvyrvrrroyrrgvorvyrrvgyggroggrrrrgyrgvgvvgvrrvrgryoogrvrrryvvgyrryorrvygrrrrrrryrorrgvoyoyyygvrrrgoyyrrrgygvoogyrvrrrygrgrooovogrryrggrvvrygygvrgrggggryrrrorygvyyrrgrrrgvyyoryvorvrgryrrrryyvrorrggryyyvrrrgovyvoogvgyorroyrvyyyvgyygorryoygrogrrrvgrvgvygovyygrvrrrrvgyyvgooryrrrryyroyorrrooogyyrrgogyvgygvoogrrvoygvvyrgvoororrvgroooovgoogrroggvvroryyyoyoyvyvvyrrvyggvoygyygoygvryyyvgyvrrgyggrryovryvyrrrrrorvrgrggvgyygogyrovrvogrvorgryrrvvgvgrvygrgyrrrvroyvovoggrgvrvrrgryrryrrggggrgvrgvyyogoygrrrygoryrvyrrryorrrrovgvrrryrorvgyygrvvggyvvygyvyyyggrvryyoorrrgvryrrvgrgvgyoryoryrogvrvyorgoggryoryrryyvrggrygvygooryggogyyggygggrrrrrvyrrgrgorgyvoryrrgrorooogrgvyrgyorvvgyoogrorrryrovogoovoogyggrgvgyygvrrvgrooygrggoovvyvrrgorrgorgryrygrrgvryrvrvrrvvrgvyrrorrorvgroorgryrrrrgvgygrrgoyggooryyrgggyoorovrygrrovgrygyoyo",
        None,
        None,
    );

    for (test, solution, assumed) in [test1, test2, test3, test4, test5].iter() {
        println!("\nroygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv");
        println!("test: {test}");
        let reordered = reorder_input(test);
        println!("reordered: {reordered}");
        println!("solution: {solution:?}");
        let inputs = reordered.chars();
        let mut position = 0u16;
        for char in inputs {
            let distance = distance(char, position);
            position += distance;
        }
        if let Some(assumed) = assumed {
            assert!(
                assumed.eq(&position),
                "failed. assumed {assumed}, result: {position}"
            );
            println!("assumed {assumed}, correct")
        } else {
            println!("result: {position}")
        }
    }
}

fn waypoint_pos(input: char) -> u8 {
    match input {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Wrong input"),
    }
}

fn distance(input: char, position: u16) -> u16 {
    let normalized = position % 6;
    let move_to = waypoint_pos(input) as u16;
    if normalized >= move_to {
        6 - (normalized - move_to)
    } else {
        move_to - normalized
    }
}

fn reorder_input(input: &'static str) -> String {
    let mut counts = [0, 0, 0, 0, 0, 0];
    let chars = ["r", "o", "y", "g", "b", "v"];
    for char in input.chars() {
        let pos = waypoint_pos(char);
        counts[pos as usize] += 1;
    }
    let mut res = "".to_string();

    let mut waypoint = 0;
    println!("counts: {counts:?}");
    for _ in 0..6 {
        let count = counts[waypoint];
        res += &str::repeat(chars[waypoint], count);
        counts[waypoint] = 0;
        println!("new res: {res}");
        let mut new_waypoint = 7;
        for k in (0..6).rev() {
            let waypoint_check = (waypoint + k) % 6;
            println!(
                "waypoint {waypoint}, count check on {}, {}",
                waypoint_check, counts[waypoint_check]
            );
            if counts[waypoint_check] > 0 {
                new_waypoint = waypoint_check;
                break;
            }
        }
        if new_waypoint == 7 {
            break;
        } else {
            waypoint = new_waypoint;
        }
    }
    res
}
