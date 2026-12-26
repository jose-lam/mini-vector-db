#[derive(Debug)]
pub struct VectorStorage {
    dim: usize,
    data: Vec<f32>,
}

impl VectorStorage {
    pub fn new(dim: usize) -> Self {
        assert!(dim > 0, "La dimension debe ser un entero positivo.");
        Self {
            dim,
            data: Vec::new(),
        }
    }

    pub fn push(&mut self, vector: &[f32]) -> u32 {
        assert_eq!(
            vector.len(),
            self.dim,
            "El vector debe tener la dimension correcta."
        );
        let id = self.len() as u32;
        self.data.extend_from_slice(vector);
        id
    }

    pub fn get(&self, id: u32) -> &[f32] {
        let start = self.dim * (id as usize);
        &self.data[start..start + self.dim]
    }

    pub fn len(&self) -> usize {
        self.data.len() / self.dim
    }

    pub fn dim(&self) -> usize {
        self.dim
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_unit_test() {
        let mut storage1 = VectorStorage::new(5);

        assert!(storage1.dim() == 5);
        assert!(storage1.is_empty());

        let v0 = [5.0, 7.0, 9.0, 1.0, 6.0];
        let v1 = [2.0, 3.0, 0.0, 8.0, 7.0];

        let id0 = storage1.push(&v0);
        let id1 = storage1.push(&v1);

        assert!(!storage1.is_empty());
        assert_eq!(storage1.len(), 2);
        assert_eq!(id0, 0);
        assert_eq!(id1, 1);

        assert_eq!(storage1.get(id0), &v0);
        assert_eq!(storage1.get(id1), &v1);
    }

    #[test]
    #[should_panic]
    fn test_mismatched_dim() {
        let mut storage1 = VectorStorage::new(3);
        storage1.push(&[1.0, 2.0]);
    }

    #[test]
    #[should_panic]
    fn test_zero_dim() {
        VectorStorage::new(0);
    }

    #[test]
    #[should_panic]
    fn test_get_out_of_bounds() {
        let mut storage1 = VectorStorage::new(3);
        storage1.push(&[1.0, 2.0, 3.0]);
        storage1.get(1);
    }
}
