#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pcg64 {
    state: u128,
    inc: u128,
}

const DEFAULT_INC: u128 = 0x5851_f42d_4c95_7f2d_1405_7b7e_f767_814f;
const MULTIPLIER: u128 = 0x2360_ed05_1fc6_5da4_4385_df64_9fcc_f645;
const SCALE: f32 = 1.0 / ((1u32 << 24) as f32);

impl Pcg64 {
    pub fn new(seed: u64) -> Self {
        let mut instancia = Self {
            state: 0,
            inc: DEFAULT_INC,
        };
        instancia.init(seed);
        instancia
    }

    fn init(&mut self, seed: u64) {
        self.step();
        self.state = self.state.wrapping_add(seed as u128);
        self.step();
    }

    fn step(&mut self) {
        self.state = self.state.wrapping_mul(MULTIPLIER).wrapping_add(self.inc);
    }

    pub fn next_u64(&mut self) -> u64 {
        self.step();
        let xsl: u64 = ((self.state >> 64) ^ (self.state)) as u64;
        let rr: u32 = (self.state >> 122) as u32;
        xsl.rotate_right(rr)
    }

    pub fn next_f32(&mut self) -> f32 {
        let mut num: f32 = (self.next_u64() >> 40) as f32;
        num *= SCALE;
        2.0 * num - 1.0
    }
    pub fn next_f32_vec(&mut self, len: usize) -> Vec<f32> {
        let mut vec_f32 = Vec::with_capacity(len);
        for _ in 0..len {
            vec_f32.push(self.next_f32());
        }
        vec_f32
    }
}
