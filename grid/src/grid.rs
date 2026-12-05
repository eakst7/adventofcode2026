use std::ops::Index;
use std::ops::IndexMut;

#[derive(Debug)]
pub struct Grid<T> {
    pub rows: usize,
    pub cols: usize,
    grid: Box<[T]>,
}

impl <T: Clone> Grid<T> {
    pub fn new(rows: usize, cols: usize, init: T) -> Self {
        let v: Vec<T> = vec![init; rows * cols];
        Grid {
            rows: rows,
            cols: cols,
            grid: v.into_boxed_slice(),
        }
    }

    pub fn from(vecs: Vec<Vec<T>>) -> Self {
        if vecs.len() == 0 || vecs[0].len() == 0 {
            panic!();
        }

        let rows = vecs.len();
        let cols = vecs[0].len();
        let v: Vec<T> = vecs.into_iter().flatten().collect();

        Grid {
            rows: rows,
            cols: cols,
            grid: v.into_boxed_slice()
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if (row >= self.rows) || (col >= self.cols) {
            return None
        }

        let i = row * self.cols + col;
        Some(&self.grid[i])
    }
}

impl <T: Clone> Index<(usize,usize)> for Grid<T> {
    type Output = T;

    fn index(&self, index: (usize,usize)) -> &Self::Output {
        let r = index.0;
        let c = index.1;

        if (r >= self.rows) || (c >= self.cols) {
            panic!();
        }

        let i = r * self.cols + c;
        &self.grid[i]
    }
}

impl <T: Clone> Index<usize> for Grid<T> {
    type Output = [T];

    fn index(&self, row: usize) -> &Self::Output {
        if row >= self.rows {
            panic!();
        }

        let i = row * self.cols;

        &self.grid[i..(i+self.cols)]
    }
}

impl <T: Clone> IndexMut<(usize,usize)> for Grid<T> {
    fn index_mut(&mut self, index: (usize,usize)) -> &mut Self::Output {
        let r = index.0;
        let c = index.1;

        if (r >= self.rows) || (c >= self.cols) {
            panic!();
        }

        let i = r * self.cols + c;

        &mut self.grid[i]
    }
}

impl <T: Clone> IndexMut<usize> for Grid<T> {
    fn index_mut(&mut self, row: usize) -> &mut Self::Output {
        if row >= self.rows {
            panic!();
        }

        let i = row * self.cols;

        &mut self.grid[i..(i+self.cols)]
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_u8() {
        let grid = Grid::new(5,10,1 as u8);
        assert_eq!(grid.rows, 5);
        assert_eq!(grid.cols, 10);
        assert_eq!(grid.grid.len(), 50);
        assert_eq!(grid.grid[0], 1);
    }

    #[test]
    fn test_new_bool() {
        let grid = Grid::new(5,10,false);
        assert_eq!(grid.rows, 5);
        assert_eq!(grid.cols, 10);
        assert_eq!(grid.grid.len(), 50);
        assert_eq!(grid.grid[0], false);
    }

   #[test]
    fn test_from() {
        let v: Vec<Vec<u8>> = vec![
            vec![0,1,2],
            vec![0,10,20]];
        let grid = Grid::from(v);
        assert_eq!(grid.rows, 2);
        assert_eq!(grid.cols, 3);
        assert_eq!(grid.grid.len(), 6);
        assert_eq!(grid[(0,0)], 0);
        assert_eq!(grid[(0,1)], 1);
        assert_eq!(grid[(1,2)], 20);
    }


    #[test]
    fn test_index_cell() {
        let grid = Grid::new(5,10,false);
        assert_eq!(grid.rows, 5);
        assert_eq!(grid.cols, 10);
        assert_eq!(grid.grid.len(), 50);
        assert_eq!(grid[(0,0)], false);
    }

    #[test]
    fn test_index_row() {
        let grid = Grid::new(5,10,false);
        assert_eq!(grid.rows, 5);
        assert_eq!(grid.cols, 10);
        assert_eq!(grid.grid.len(), 50);
        assert_eq!(grid[0].len(), 10);
        assert_eq!(grid[0][0], false);
    }

   #[test]
    fn test_set_cell() {
        let mut grid = Grid::new(5,10,false);
        grid[(1,2)] = true;
        assert_eq!(grid[(0,0)], false);
        assert_eq!(grid[(1,2)], true);
    }

   #[test]
    fn test_set_cell_by_row() {
        let mut grid = Grid::new(5,10,false);
        grid[1][2] = true;
        assert_eq!(grid[(0,0)], false);
        assert_eq!(grid[(1,2)], true);
    }

}