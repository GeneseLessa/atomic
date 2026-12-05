use crate::memory::CacheLine;

// Executa uma transição booleana vetorial: (A XOR B) AND MASK
// Processa 512 bits de uma vez sem multiplicações
#[inline(always)]
pub fn evaluate_block(a: &CacheLine, b: &CacheLine, mask: &CacheLine) -> CacheLine {
    let mut result = CacheLine::default();
    
    // O LLVM auto-vetoriza este loop em instruções SIMD (AVX/NEON)
    for i in 0..8 {
        result.data[i] = (a.data[i] ^ b.data[i]) & mask.data[i];
    }
    
    result
}
