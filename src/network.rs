use crate::memory::AlignedBuffer;
use crate::simd::evaluate_block;
use rayon::prelude::*;

pub struct BooleanNetwork {
    pub current_state: AlignedBuffer,
    pub next_state: AlignedBuffer,
    pub rules_mask: AlignedBuffer,
    pub neighbors: AlignedBuffer,
}

impl BooleanNetwork {
    pub fn new(num_blocks: usize) -> Self {
        let mut rules = AlignedBuffer::with_capacity(num_blocks);
        let mut neigh = AlignedBuffer::with_capacity(num_blocks);
        
        // Inicializa máscaras de exemplo
        for i in 0..num_blocks {
            for j in 0..8 {
                rules.blocks[i].data[j] = 0xAAAAAAAAAAAAAAAA; // Padrão alternado
                neigh.blocks[i].data[j] = 0xFFFFFFFFFFFFFFFF; 
            }
        }

        Self {
            current_state: AlignedBuffer::with_capacity(num_blocks),
            next_state: AlignedBuffer::with_capacity(num_blocks),
            rules_mask: rules,
            neighbors: neigh,
        }
    }

    // Executa um passo de inferência em paralelo em todos os cores
    pub fn step(&mut self) {
        let src = &self.current_state.blocks;
        let neigh = &self.neighbors.blocks;
        let mask = &self.rules_mask.blocks;
        
        // Rayon divide os chunks entre as threads sem locks
        self.next_state.blocks
            .par_iter_mut()
            .enumerate()
            .for_each(|(i, next_block)| {
                *next_block = evaluate_block(&src[i], &neigh[i], &mask[i]);
            });

        // Troca os buffers (Duplo Buffering)
        std::mem::swap(&mut self.current_state, &mut self.next_state);
    }
}
