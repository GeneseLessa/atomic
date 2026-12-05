// Força o alinhamento exato de uma linha de cache (64 bytes)
#[repr(align(64))]
#[derive(Clone, Copy, Debug)]
pub struct CacheLine {
    // 8 u64s * 8 bytes = 64 bytes exatos
    pub data: [u64; 8], 
}

impl Default for CacheLine {
    fn default() -> Self {
        Self { data: [0; 8] }
    }
}

pub struct AlignedBuffer {
    // Vetor contíguo na heap
    pub blocks: Vec<CacheLine>, 
}

impl AlignedBuffer {
    pub fn with_capacity(num_blocks: usize) -> Self {
        Self {
            blocks: vec![CacheLine::default(); num_blocks],
        }
    }
}
