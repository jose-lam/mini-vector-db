pub mod flat;
pub use flat::FlatIndex;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SearchResult {
    pub id: u32,
    pub distance: f32,
}

impl SearchResult {
    pub fn new(id: u32, distance: f32) -> Self {
        Self { id, distance }
    }
}

pub trait VectorIndex {
    fn insert(&mut self, vector: &[f32]) -> u32;
    fn search(&self, query: &[f32], k: usize) -> Vec<SearchResult>;
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
