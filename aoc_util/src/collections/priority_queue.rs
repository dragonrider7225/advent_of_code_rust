/// A priority queue is a list of values which can provide the value with the highest priority in
/// constant time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PriorityQueue<P, T> {
    values: Vec<(P, T)>,
}

impl<P, T> PriorityQueue<P, T> {
    /// Creates an empty PriorityQueue.
    pub const fn new() -> Self {
        Self { values: Vec::new() }
    }

    /// Returns true if and only if [`self.peek()`]`.is_none()`.
    ///
    /// [`self.peek()`]: #method.peek
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Returns the number of values in the queue.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns a reference to the element that would be returned by [`self.pop()`].
    ///
    /// [`self.pop()`]: #method.pop
    pub fn peek(&self) -> Option<&T> {
        self.values.first().map(|(_, value)| value)
    }

    /// Like [`peek()`] except that the priority of the element is also returned.
    pub fn peek_with_priority(&self) -> Option<(&T, &P)> {
        self.values
            .first()
            .map(|(priority, value)| (value, priority))
    }

    /// A convenience method for `(&self).into_iter()`.
    pub fn iter(&self) -> Iter<'_, P, T> {
        self.into_iter()
    }
}

impl<P, T> PriorityQueue<P, T>
where
    P: Ord,
{
    /// Returns the element in the queue with the greatest priority.
    pub fn pop(&mut self) -> Option<T> {
        self.remove(0).map(|(value, _)| value)
    }

    /// Like [`pop()`] except that the actual priority of the returned value is also returned.
    pub fn pop_with_priority(&mut self) -> Option<(T, P)> {
        self.remove(0)
    }

    /// Inserts `value` into the queue with priority `priority`.
    pub fn insert(&mut self, value: T, priority: P) {
        let mut idx = self.len();
        self.values.push((priority, value));
        while idx > 0 {
            let parent_idx = (idx - 1) / 2;
            if self.values[parent_idx].0 < self.values[idx].0 {
                self.values.swap(parent_idx, idx);
                idx = parent_idx;
            } else {
                break;
            }
        }
    }

    /// Like [`insert()`] except that the priority is `priority_fn(&value)` instead of being passed
    /// in directly.
    ///
    /// [`insert()`]: #method.insert
    pub fn insert_with_fn<F>(&mut self, value: T, priority_fn: F)
    where
        F: FnOnce(&T) -> P,
    {
        let priority = priority_fn(&value);
        self.insert(value, priority)
    }

    /// Remove the element stored at index `idx`, rebalancing the heap as necessary.
    fn remove(&mut self, mut idx: usize) -> Option<(T, P)> {
        if self.is_empty() {
            return None;
        }
        while idx > 0 {
            let parent_idx = (idx - 1) / 2;
            self.values.swap(idx, parent_idx);
            idx = parent_idx;
        }
        let ret = Some(self.values.swap_remove(0)).map(|(priority, element)| (element, priority));
        loop {
            let left_idx = 2 * idx + 1;
            let right_idx = left_idx + 1;
            let left = self.values.get(left_idx);
            let right = self.values.get(right_idx);
            match (left, right) {
                (Some((left_priority, _)), Some((right_priority, _)))
                    if left_priority > right_priority =>
                {
                    let (current_priority, _) = &self.values[idx];
                    if left_priority > current_priority {
                        self.values.swap(idx, left_idx);
                        idx = left_idx;
                        continue;
                    } else {
                        break;
                    }
                }
                (Some(_), Some((right_priority, _))) => {
                    let (current_priority, _) = &self.values[idx];
                    if right_priority > current_priority {
                        self.values.swap(idx, right_idx);
                        idx = right_idx;
                        continue;
                    } else {
                        break;
                    }
                }
                (Some((left_priority, _)), None) => {
                    let (current_priority, _) = &self.values[idx];
                    if left_priority > current_priority {
                        self.values.swap(idx, left_idx);
                        idx = left_idx;
                        continue;
                    } else {
                        break;
                    }
                }
                (None, Some(_)) => unreachable!("There cannot be holes in a Vec"),
                (None, None) => break,
            }
        }
        ret
    }
}

impl<P, T> PriorityQueue<P, T>
where
    P: Ord,
    T: Eq,
{
    /// Selects and removes an arbitrary value in the queue equal to `value` if such a value exists
    /// then inserts `value` with priority `priority`. If a value was removed, it and its priority
    /// are returned.
    pub fn replace(&mut self, value: T, priority: P) -> Option<(T, P)> {
        self.replace_by(value, priority, PartialEq::eq)
    }

    /// Like [`replace()`] except that the priority is `priority_fn(&value)` instead of being
    /// passed in directly.
    ///
    /// [`replace()`]: #method.replace
    pub fn replace_with_fn<F>(&mut self, value: T, priority_fn: F) -> Option<(T, P)>
    where
        F: FnOnce(&T) -> P,
    {
        let priority = priority_fn(&value);
        self.replace(value, priority)
    }
}

impl<P, T> PriorityQueue<P, T>
where
    P: Ord,
{
    /// Like [`replace()`] except that comparison between values is done by `eq` instead of
    /// [`PartialEq::eq`].
    ///
    /// [`replace()`]: #method.replace
    pub fn replace_by<E>(&mut self, value: T, priority: P, mut eq: E) -> Option<(T, P)>
    where
        E: FnMut(&T, &T) -> bool,
    {
        let ret = (0..self.len())
            .find(|&idx| eq(&self.values[idx].1, &value))
            .and_then(|idx| self.remove(idx));
        self.insert(value, priority);
        ret
    }

    /// Like [`replace()`] except that the priority is `priority_fn(&value)` instead of being
    /// passed in directly and comparison between values is done by `eq` instead of
    /// [`PartialEq::eq`].
    ///
    /// [`replace()`]: #method.replace
    pub fn replace_with_fn_by<F, E>(&mut self, value: T, priority_fn: F, eq: E) -> Option<(T, P)>
    where
        F: FnOnce(&T) -> P,
        E: FnMut(&T, &T) -> bool,
    {
        let priority = priority_fn(&value);
        self.replace_by(value, priority, eq)
    }
}

impl<P, T> Default for PriorityQueue<P, T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<P, T> FromIterator<(T, P)> for PriorityQueue<P, T>
where
    P: Ord,
{
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = (T, P)>,
    {
        iter.into_iter()
            .fold(Self::default(), |mut acc, (value, priority)| {
                acc.insert(value, priority);
                acc
            })
    }
}

impl<P, T> IntoIterator for PriorityQueue<P, T> {
    type IntoIter = IntoIter<P, T>;
    type Item = (T, P);

    fn into_iter(self) -> Self::IntoIter {
        fn swap<L, R>((l, r): (L, R)) -> (R, L) {
            (r, l)
        }

        self.values.into_iter().map(swap as _)
    }
}

type IntoIter<P, T> = std::iter::Map<std::vec::IntoIter<(P, T)>, fn((P, T)) -> (T, P)>;

impl<'a, P, T> IntoIterator for &'a PriorityQueue<P, T> {
    type IntoIter = Iter<'a, P, T>;
    type Item = (&'a T, &'a P);

    fn into_iter(self) -> Self::IntoIter {
        Iter { back: self, idx: 0 }
    }
}

/// An iterator over references to the values of a priority queue and their associated priorities.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Iter<'a, P, T> {
    back: &'a PriorityQueue<P, T>,
    idx: usize,
}

impl<'a, P, T> Iterator for Iter<'a, P, T> {
    type Item = (&'a T, &'a P);

    fn next(&mut self) -> Option<Self::Item> {
        let ret = self
            .back
            .values
            .get(self.idx)
            .map(|(priority, value)| (value, priority));
        self.idx += 1;
        ret
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert() {
        let mut queue = PriorityQueue::new();
        for (i, j) in (0..5).rev().zip(5..10) {
            queue.insert(i, i);
            queue.insert(j, j);
        }
        let expected = PriorityQueue {
            values: Vec::from_iter([9, 8, 6, 5, 7, 3, 1, 4, 0, 2].into_iter().map(|x| (x, x))),
        };
        assert_eq!(queue, expected);
    }

    #[test]
    fn test_pop() {
        let mut queue = PriorityQueue {
            values: Vec::from_iter([9, 8, 6, 5, 7, 3, 1, 4, 0, 2].into_iter().map(|x| (x, x))),
        };
        for i in (0..10).rev() {
            assert_eq!(queue.pop(), Some(i));
        }
        assert_eq!(queue.pop(), None);
    }

    #[test]
    fn reordering_stops_before_leaf() {
        // Test provided by DoctOSr in #48
        let mut queue = PriorityQueue::from_iter([3, 1, 2].into_iter().map(|x| (x, x)));
        for i in (1..4).rev() {
            assert_eq!(queue.pop(), Some(i));
        }
        assert_eq!(queue.pop(), None);
    }
}
