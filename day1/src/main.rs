use std::fs::File;
use std::io::{
    BufRead, BufReader
};
use std::collections::HashMap;

fn main() {
    part2();
}

#[allow(unused)]
fn part1() {
    let file = File::open("input.txt").unwrap();
    let mut reader = BufReader::new(file);
    let mut contents = String::new();

    let mut map: HashMap<u32, u32> = HashMap::new();

    let mut bytes_read = reader.read_line(&mut contents).unwrap();
    while bytes_read > 0 {
        let x: u32 = contents.trim().parse().unwrap();


        map.entry(x).and_modify(|e| { *e += 1 }).or_insert(1);

        println!("{}: {} {} {}", &bytes_read, &contents.trim(), &x, map.get(&x).unwrap());

        contents.clear();

        
        bytes_read = reader.read_line(&mut contents).unwrap();

    }

    for (k,v) in map.iter() {
        println!("{} -> {}", &k, &v);
    }


    let mut one = (0, 0);
    let mut two = (0, 0);
    let mut thr = (0, 0);

    for (k,v) in map {
        println!("({},{}), ({},{}), ({},{})    ({},{})", one.0, one.1, two.0, two.1, thr.0, thr.1, k, v);
        if v > one.1 {
            thr = two;
            two = one;
            one = (k,v);
        } else if v > two.1 {
            thr = two;
            two = (k,v);
        } else if v > thr.1 {
            thr = (k,v);
        }
    }

    println!("{} -> {}", one.0, one.1);
    println!("{} -> {}", two.0, two.1);
    println!("{} -> {}", thr.0, thr.1);

    let product = one.0 * two.0 * thr.0;

    println!("Product: {}", product);
}

fn part2() {
    let file = File::open("input.txt").unwrap();
    let mut reader = BufReader::new(file);
    let mut contents = String::new();

    let mut map: HashMap<u32, u32> = HashMap::new();

    let mut bytes_read = reader.read_line(&mut contents).unwrap();
    while bytes_read > 0 {
        let x: u32 = contents.trim().parse().unwrap();


        map.entry(x).and_modify(|e| { *e += 1 }).or_insert(1);

        println!("{}: {} {} {}", &bytes_read, &contents.trim(), &x, map.get(&x).unwrap());

        contents.clear();

        
        bytes_read = reader.read_line(&mut contents).unwrap();

    }

    for (k,v) in map.iter() {
        println!("{} -> {}", &k, &v);
    }


    let mut one = (0, u32::MAX);
    let mut two = (0, u32::MAX);
    let mut thr = (0, u32::MAX);

    for (k,v) in map {
        println!("({},{}), ({},{}), ({},{})    ({},{})", one.0, one.1, two.0, two.1, thr.0, thr.1, k, v);
        if v < one.1 {
            thr = two;
            two = one;
            one = (k,v);
        } else if v < two.1 {
            thr = two;
            two = (k,v);
        } else if v < thr.1 {
            thr = (k,v);
        }
    }

    println!("{} -> {}", one.0, one.1);
    println!("{} -> {}", two.0, two.1);
    println!("{} -> {}", thr.0, thr.1);

    let product = one.0 * two.0 * thr.0;

    println!("Product: {}", product);
}
