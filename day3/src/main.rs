pub mod grid;

use std::fs::File;
use std::io::{
    BufReader, Read
};

use grid::Grid;

fn read_to_grid(file: File) -> Grid<bool> {
    
    let mut rows: Vec<Vec<bool>> = Vec::new();
    let mut col: Vec<bool> = Vec::new();

    let reader = BufReader::new(file);
    for b in reader.bytes() {
        match char::from(b.unwrap()) {
            '#' => { col.push(true) }
            '.' => { col.push(false) }
            '\n' => {
                rows.push(col);
                col = Vec::new()
            }
            _ => { panic!() }
        }
    }
    rows.push(col);

    Grid::from(rows)
}

fn check_for_squares(grid: &Grid<bool>, r: usize, c: usize) -> usize {
    let mut count = 0;
    for x in (c+1)..grid.cols {
        if grid[r][x] {
            let d = x-c;

            let botleft = grid.get(r+d,c);
            if botleft.is_none() { continue; }
            if !botleft.unwrap() { continue; }

            let botrght = grid.get(r+d,x);
            if botrght.is_none() { continue; }
            if !botrght.unwrap() { continue; }

            println!("{},{} {}", &r, &c, &d);

            count += 1;
        }
    }

    count
}

#[allow(unused)]
fn part1() {
    let file = File::open("input.txt").unwrap();
    let grid = read_to_grid(file);

    println!("{:?}", grid);

    let mut squares = 0;
    for r in 0..grid.rows {
        for c in 0..grid.cols {
            if grid[(r,c)] {
                squares += check_for_squares(&grid, r, c)
            }
        }
        println!("");
    }

    println!("squares = {}", &squares);

}

fn check_for_rotated_squares(grid: &Grid<bool>, r: usize, c: usize) -> usize {
    // topleft is at r,c
    // toprght is at y,x
    // botrght is at y+dx,x-dy
    // botleft is at r+dx,c-dy


    let mut count = 0;
    for y in r..grid.rows {
        for x in (c+1)..grid.cols {
            if grid[y][x] {
                let dx = x-c;
                let dy = y-r;

                if r+dx > grid.rows || dy > c { continue; }
                if y+dx > grid.rows || dy > x { continue; }

                let botleft = grid.get(r+dx,c-dy);
                if botleft.is_none() { continue; }
                if !botleft.unwrap() { continue; }

                let botrght = grid.get(y+dx,x-dy);
                if botrght.is_none() { continue; }
                if !botrght.unwrap() { continue; }

                println!("{},{} {} {}", &r, &c, &dx, &dy);

                count += 1;
            }
        }
    }

    count
}


fn part2() {
    let grid = read_to_grid(File::open("input.txt").unwrap());

    println!("{:?}", grid);

    let mut squares = 0;
    for r in 0..grid.rows {
        for c in 0..grid.cols {
            if grid[(r,c)] {
                squares += check_for_rotated_squares(&grid, r, c)
            }
        }
        println!("");
    }

    println!("squares = {}", &squares);

}


fn main() {
    part2()
}