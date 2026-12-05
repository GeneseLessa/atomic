# Atomic: Boolean Inference Engine & Logic Learning

Um motor de inferência booleano de altíssima performance e aprendizado por reforço lógico, construído em **Rust**. Este projeto prova que é possível quebrar a dependência de GPUs e processamento matricial pesado, alcançando **~190 bilhões de operações por segundo** em CPUs comuns através de simpatia mecânica ao hardware (*Data-Oriented Design*) e Máquinas de Tsetlin.

---

## 🧠 Paradigma: Por que Lógica em vez de Matrizes?

A Inteligência Artificial moderna (LLMs e Deep Learning) enfrenta uma "parede termodinâmica" devido a dois gargalos:
1. **Gargalo de Memória (Von Neumann):** O custo absurdo de buscar pesos contínuos (FP32) na RAM.
2. **Caixa Preta Matemática:** Multiplicações matriciais massivas que exigem GPUs dedicadas e tornam as decisões inexplicáveis.

O **Atomic** substitui a matemática contínua por **lógica discreta (bits)**:
* **Inferência SIMD/SWAR:** Operações bitwise puras (`XOR`, `AND`, `POPCNT`) executadas diretamente nos registradores vetoriais da CPU.
* **Aprendizado sem Gradiente:** Baseado em **Máquinas de Tsetlin (Tsetlin Machines)**. Autômatos negociam regras lógicas via reforço estocástico (Recompensa/Penalidade), convergindo para Equilíbrios de Nash sem retropropagação (*backpropagation*).
* **Explicabilidade Absoluta:** A IA não gera matrizes de pesos; ela cospe fórmulas proposicionais legíveis por humanos.

---

## ⚡ Arquitetura & Engenharia de Performance

O motor foi desenhado do zero para extrair o máximo das CPUs modernas:

1. **Alinhamento de Cache (`CacheLine`):** Estruturas forçadas a blocos exatos de **64 bytes** (`#[repr(align(64))]`). Isso elimina *cache misses* e permite que o *Hardware Prefetcher* alimente o cache L1 continuamente.
2. **Vetorização Automática (LLVM):** Buffers planos contínuos (`Box<[u64]>`) que o compilador traduz para instruções massivas (AVX2/AVX-512/NEON).
3. **Paralelismo Determinístico:** Execução multicore via `rayon` com duplo *buffering*, garantindo zero *locks*, zero contenção de memória e zero *Garbage Collection*.

---

## 📊 Benchmarks Reais (MacBook Air M4)

Execução do motor de inferência em modo release (`RUSTFLAGS="-C target-cpu=native" cargo run --release`):

* **8.388.608 bits (Estados Booleanos):**
  * Tempo por passo: **63.99 microssegundos**
  * Vazão: **~131 Bilhões de operações/segundo**
* **134.217.728 bits (Escala 16x):**
  * Tempo por passo: **707.38 microssegundos**
  * Vazão: **~189.8 Bilhões de operações/segundo**
  * *Nota: Escalabilidade super-linear. O tempo subiu apenas 11x para um volume 16x maior devido à saturação perfeita dos registradores SIMD.*

---

## 🧪 Prova de Conceito: Aprendizado do XOR

O repositório inclui a demonstração de aprendizado lógico onde a rede descobre a função XOR a partir do zero:

```text
Iniciando treinamento por reforço lógico (XOR)...
-> Convergiu com estabilidade absoluta na época 160!

Regras Lógicas Aprendidas pela IA:
Cláusula 0 [Vota CLASSE 1]: SE (NOT x0 AND x1)
Cláusula 1 [Vota CLASSE 1]: SE (x0 AND NOT x1)
Cláusula 4 [Vota CLASSE 0]: SE (x0 AND x1)
Cláusula 6 [Vota CLASSE 0]: SE (NOT x0 AND NOT x1)

(Tempo total de execução: 0.03 segundos).
```
---

## 🚀 Como Executar

PRÉ-REQUISITOS

Rust (Toolchain estável)

COMPILAÇÃO E EXECUÇÃO

Para que o compilador desbloqueie as instruções vetoriais máximas da sua CPU, sempre execute com flags nativas:

```bash
RUSTFLAGS="-C target-cpu=native" cargo run --release
```

---

## 📜 Licença
MIT
