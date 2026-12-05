use std::cmp::Ordering;
use std::fs::File;
use std::io::{
    BufReader, Read
};

fn main() {
    //part1();
    part2();
}

#[allow(unused)]
fn part1() {
    let file = File::open("input.txt").unwrap();
    let mut reader = BufReader::new(file);
    let mut contents = String::new();
    let _bytes_read = reader.read_to_string(&mut contents).unwrap();

    // roygbv
    // 123456

    // r->o = 1  1->2 = 1   2-1 = 1
    // r->y = 2  1->3 = 2   3-1 = 2
    // ...
    // r->r = 6  1->1 = 6   1-1 = 0 -> 6

    // o->r = 5  2->1 = 5   1-2 = -1 -> 6 - 1 = 5
    // o->o = 6  2->2 = 6   2-2 = 0  -> 6 - 0 = 5
    // o->y = 1  2->3 = 1   3-2 = 1  -> 1

    let vec: Vec<i8> = contents.chars().map(|c| {
        let v = match c {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => panic!()
        };
        v}).collect();

    println!("{}", &contents);
    println!("{:?}", &vec);

    let mut steps = 0 as i32;
    let mut p1 = 1 as i8;
    for p2 in vec {
        let diff: i8 = p2 - p1;
        println!("steps {} p2 {} p1 {} diff {}", steps, p2, p1, diff);

        if diff <= 0 {
            steps += 6 + diff as i32;
        } else {
            steps += diff as i32;
        }

        p1 = p2;
    }

    println!("steps: {}", steps);

}

fn part2() {
    let file = File::open("input.txt").unwrap();
    let mut reader = BufReader::new(file);
    let mut contents = String::new();
    let _bytes_read = reader.read_to_string(&mut contents).unwrap();

    // roygbv
    // 123456

    // r->o = 1  1->2 = 1   2-1 = 1
    // r->y = 2  1->3 = 2   3-1 = 2
    // ...
    // r->r = 6  1->1 = 6   1-1 = 0 -> 6

    // o->r = 5  2->1 = 5   1-2 = -1 -> 6 - 1 = 5
    // o->o = 6  2->2 = 6   2-2 = 0  -> 6 - 0 = 5
    // o->y = 1  2->3 = 1   3-2 = 1  -> 1

    let mut vec: Vec<i8> = contents.chars().map(|c| {
        let v = match c {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => panic!()
        };
        v}).collect();

    println!("{}", &contents);
    println!("{:?}", &vec);

    vec.sort_by(|a,b| {
        if *a == *b {
            return Ordering::Equal;
        }

        if *a == 1 {
            return Ordering::Less;
        }
        if *b == 1 {
            return Ordering::Greater;
        }

        return b.cmp(a);
    });

    println!("{:?}", &vec);

    let mut steps = 0 as i32;
    let mut p1 = 1 as i8;
    for p2 in vec {
        let diff: i8 = p2 - p1;
        println!("steps {} p2 {} p1 {} diff {}", steps, p2, p1, diff);

        if diff <= 0 {
            steps += 6 + diff as i32;
        } else {
            steps += diff as i32;
        }

        p1 = p2;
    }

    println!("steps: {}", steps);


}
