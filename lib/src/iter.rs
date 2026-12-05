use core::fmt;

use crate::debugln;

pub trait Permutations<T> {
    fn permutations(self, k: usize) -> PermutationsIterator<T>;
}

impl<T> Permutations<T> for Vec<T> {
    fn permutations(self, k: usize) -> PermutationsIterator<T> {
        PermutationsIterator::new(k, self)
    }
}

#[derive(PartialEq, Debug)]
enum PermutationsStage {
    Begin,
    Yield,
    End,
}

pub struct PermutationsIterator<T> {
    stage: PermutationsStage,
    state: Vec<usize>,
    k: usize,
    items: Vec<T>,
}

impl<T> PermutationsIterator<T> {
    pub fn new(k: usize, items: Vec<T>) -> PermutationsIterator<T> {
        Self {
            k,
            items,
            state: vec![0; k],
            stage: PermutationsStage::Begin,
        }
    }
}

impl<T> Iterator for PermutationsIterator<T>
where
    T: Clone,
    T: Copy,
    T: fmt::Debug,
{
    type Item = Vec<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.items.is_empty() || self.stage == PermutationsStage::End {
            return None;
        }

        if self.state.iter().all(|s| *s == self.items.len() - 1) {
            self.stage = PermutationsStage::End;
            return None;
        }

        if self.stage == PermutationsStage::Begin {
            self.stage = PermutationsStage::Yield;

            return Some((0..self.k).map(|_| self.items[0]).collect());
        }

        self.state[self.k - 1] += 1;
        for i in (1..self.k).rev() {
            if self.state[i] == self.items.len() {
                self.state[i] = 0;
                self.state[i - 1] += 1;
            }
        }

        Some(self.state.iter().map(|i| self.items[*i]).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permutations() {
        let items = [1, 2, 3].to_vec();

        let mut p = PermutationsIterator::new(2, items);

        assert_eq!(Some([1, 1].to_vec()), p.next());
        assert_eq!(Some([1, 2].to_vec()), p.next());
        assert_eq!(Some([1, 3].to_vec()), p.next());
        assert_eq!(Some([2, 1].to_vec()), p.next());
        assert_eq!(Some([2, 2].to_vec()), p.next());
        assert_eq!(Some([2, 3].to_vec()), p.next());
        assert_eq!(Some([3, 1].to_vec()), p.next());
        assert_eq!(Some([3, 2].to_vec()), p.next());
        assert_eq!(Some([3, 3].to_vec()), p.next());
        assert_eq!(None, p.next());
    }
}
