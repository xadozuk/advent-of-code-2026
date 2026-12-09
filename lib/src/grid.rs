use std::{
    fmt,
    ops::{Index, IndexMut},
};

#[derive(Debug)]
pub struct Grid<T> {
    grid: Vec<Vec<T>>,
}

impl<'a, T> Grid<T> {
    pub fn new() -> Self {
        Self { grid: vec![] }
    }

    pub fn at_ref(&self, i: i128, j: i128) -> Option<&T> {
        if i < 0
            || j < 0
            || i as usize >= self.grid.len()
            || self.grid.is_empty()
            || j as usize >= self.grid[0].len()
        {
            return None;
        }

        Some(&self.grid[i as usize][j as usize])
    }

    pub fn at_mut(&'a mut self, i: i128, j: i128) -> Option<&'a mut T> {
        if i < 0
            || j < 0
            || i as usize >= self.grid.len()
            || self.grid.is_empty()
            || j as usize >= self.grid[0].len()
        {
            return None;
        }

        Some(&mut self.grid[i as usize][j as usize])
    }

    pub fn set_at(&mut self, i: i128, j: i128, item: T) {
        if let Some(v) = self.at_mut(i, j) {
            *v = item
        }
    }

    pub fn height(&self) -> usize {
        self.grid.len()
    }

    pub fn width(&self) -> usize {
        if self.grid.is_empty() {
            return 0;
        }

        self.grid[0].len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.grid.iter().flat_map(|line| line.iter())
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.grid.iter_mut().flat_map(|line| line.iter_mut())
    }

    pub fn iter_enumerate(&self) -> impl Iterator<Item = (usize, usize, &T)> {
        self.grid
            .iter()
            .enumerate()
            .flat_map(|(i, line)| line.iter().enumerate().map(move |(j, item)| (i, j, item)))
    }

    pub fn iter_enumerate_mut(&mut self) -> impl Iterator<Item = (usize, usize, &mut T)> {
        self.grid.iter_mut().enumerate().flat_map(|(i, line)| {
            line.iter_mut()
                .enumerate()
                .map(move |(j, item)| (i, j, item))
        })
    }
}

impl<T> Grid<T>
where
    T: Copy,
{
    pub fn at(&self, i: i128, j: i128) -> Option<T> {
        self.at_ref(i, j).copied()
    }
}

impl<T> Default for Grid<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for Grid<T>
where
    T: Clone,
{
    fn clone(&self) -> Self {
        Self {
            grid: self.grid.clone(),
        }
    }
}

impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;

    fn index(&self, (i, j): (usize, usize)) -> &Self::Output {
        &self.grid[i][j]
    }
}

impl<T> IndexMut<(usize, usize)> for Grid<T> {
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut Self::Output {
        &mut self.grid[i][j]
    }
}

impl<T> From<Vec<Vec<T>>> for Grid<T> {
    fn from(grid: Vec<Vec<T>>) -> Self {
        Self { grid }
    }
}

impl<T> fmt::Display for Grid<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for line in &self.grid {
            for item in line {
                write!(f, "{}", item)?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}
