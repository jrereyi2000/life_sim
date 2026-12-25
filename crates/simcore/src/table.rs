//! A list of things with an id, kept sorted by id. Ids only grow, so pushing is cheap and order is stable.
use serde::{Deserialize, Serialize};

pub trait HasId {
    fn id(&self) -> u32;
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Table<T>(pub Vec<T>);

impl<T> Default for Table<T> {
    fn default() -> Self {
        Table(Vec::new())
    }
}

impl<T: HasId> Table<T> {
    pub fn index(&self, id: u32) -> Option<usize> {
        self.0.binary_search_by(|t| t.id().cmp(&id)).ok()
    }
    pub fn get(&self, id: u32) -> Option<&T> {
        self.index(id).map(|i| &self.0[i])
    }
    pub fn get_mut(&mut self, id: u32) -> Option<&mut T> {
        match self.index(id) {
            Some(i) => Some(&mut self.0[i]),
            None => None,
        }
    }
    pub fn insert(&mut self, t: T) {
        match self.0.binary_search_by(|x| x.id().cmp(&t.id())) {
            Ok(i) => self.0[i] = t,
            Err(i) => self.0.insert(i, t),
        }
    }
    pub fn remove(&mut self, id: u32) -> Option<T> {
        self.index(id).map(|i| self.0.remove(i))
    }
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.0.iter()
    }
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.0.iter_mut()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
