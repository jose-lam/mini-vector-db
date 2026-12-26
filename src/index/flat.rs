use super::{SearchResult, VectorIndex};
use crate::distance::DistanceMetric;
use crate::storage::VectorStorage;

#[derive(Debug)]
pub struct FlatIndex {
    storage: VectorStorage,
    metric: DistanceMetric,
}

impl FlatIndex {
    pub fn new(dim: usize, metric: DistanceMetric) -> Self {
        Self {
            storage: VectorStorage::new(dim),
            metric,
        }
    }
}

impl VectorIndex for FlatIndex {
    fn insert(&mut self, vector: &[f32]) -> u32 {
        self.storage.push(vector)
    }
    fn search(&self, query: &[f32], k: usize) -> Vec<SearchResult> {
        assert_eq!(
            query.len(),
            self.storage.dim(),
            "La query debe tener la dimension correcta."
        );

        if k == 0 || self.storage.is_empty() {
            return Vec::new();
        }

        let mut vec_dist: Vec<SearchResult> = Vec::with_capacity(self.storage.len());

        for id in 0..self.len() {
            let id = id as u32;
            let vec = self.storage.get(id);
            let distance = self.metric.distance(vec, query);
            vec_dist.push(SearchResult { id, distance });
        }

        vec_dist.sort_unstable_by(|a, b| a.distance.total_cmp(&b.distance));
        vec_dist.truncate(k);

        vec_dist
    }
    fn len(&self) -> usize {
        self.storage.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_unit_test() {
        let v0 = [3.5, -5.0, 1.0, 2.0]; // norma = 6.5
        let v1 = [11.0, -6.0, -2.0, 8.0]; // norma = 15.0
        let v2 = [1.0, -1.0, 0.5, 2.0]; // norma = 2.5
        let v3 = [4.0, -6.0, 2.0, -0.5]; // norma = 7.5
        let query = [2.0, -3.0, 2.5, 1.0]; // norma = 4.5

        let cases = [
            (DistanceMetric::L2, [0, 2, 3, 1], [9.5, 10.0, 15.5, 159.25]),
            (
                DistanceMetric::Dot,
                [1, 3, 0, 2],
                [-43.0, -30.5, -26.5, -8.25],
            ),
            (
                DistanceMetric::Cosine,
                [0, 3, 2, 1],
                [11.0 / 117.0, 13.0 / 135.0, 4.0 / 15.0, 49.0 / 135.0],
            ),
        ];

        for (metric, expected_ids, expected_dists) in cases {
            let mut index = FlatIndex::new(4, metric);
            assert!(index.is_empty());

            let id0 = index.insert(&v0);
            let id1 = index.insert(&v1);
            let id2 = index.insert(&v2);
            let id3 = index.insert(&v3);

            assert!(!index.is_empty());
            assert_eq!(index.len(), 4);
            assert_eq!([id0, id1, id2, id3], [0, 1, 2, 3]);

            assert!(index.search(&query, 0).is_empty());

            for k in 3..=5 {
                let results = index.search(&query, k);
                assert_eq!(results.len(), k.min(index.len()));

                for (i, result) in results.iter().enumerate() {
                    assert_eq!(result.id, expected_ids[i]);
                    assert!((result.distance - expected_dists[i]).abs() < 1e-6);
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "La query debe tener la dimension correcta.")]
    fn test_mismatched_dim() {
        let index = FlatIndex::new(4, DistanceMetric::L2);
        index.search(&[1.0, 2.0], 1);
    }

    #[test]
    fn test_search_empty_index() {
        let index = FlatIndex::new(4, DistanceMetric::L2);
        assert!(index.search(&[1.0, 2.0, 3.0, 4.0], 3).is_empty());
    }
}
