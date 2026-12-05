use rand::Rng;

// Cada autômato é um contador simples (ex: de 1 a 200)
// Estado > 100 significa: "INCLUIR este bit na regra"
// Estado <= 100 significa: "EXCLUIR este bit da regra"
#[derive(Clone)]
struct TsetlinAutomaton {
    state: i32,
    max_state: i32,
}

impl TsetlinAutomaton {
    fn new() -> Self {
        Self {
            state: 1, // Começa neutro na fronteira de decisão
            max_state: 200,
        }
    }

    fn reward(&mut self) {
        if self.state < self.max_state {
            self.state += 1;
        }
    }

    fn penalize(&mut self) {
        if self.state > 1 {
            self.state -= 1;
        }
    }

    // Decisão booleana: o bit participa da regra?
    fn is_included(&self) -> bool {
        self.state > (self.max_state / 2)
    }
}

// Uma "Cláusula" é uma regra lógica (ex: A AND NOT B)
struct Clause {
    // Para 2 entradas (x0, x1), temos 4 literais: [x0, NOT x0, x1, NOT x1]
    automata: [TsetlinAutomaton; 4],
    polarity: i32, // +1 vota para classe 1, -1 vota para classe 0
}

impl Clause {
    fn new(polarity: i32) -> Self {
        Self {
            automata: [
                TsetlinAutomaton::new(),
                TsetlinAutomaton::new(),
                TsetlinAutomaton::new(),
                TsetlinAutomaton::new(),
            ],
            polarity,
        }
    }

    // Avalia a regra lógica para uma entrada [x0, x1]
    fn evaluate(&self, x: [bool; 2]) -> bool {
        let literals = [x[0], !x[0], x[1], !x[1]];
        
        for i in 0..4 {
            // Se o autômato decidiu INCLUIR, mas o literal é FALSO, a regra falha (AND)
            if self.automata[i].is_included() && !literals[i] {
                return false;
            }
        }
        true // Regra disparou!
    }

    // Feedback: Reforça ou penaliza os autômatos com base no acerto/erro
    fn feedback(&mut self, x: [bool; 2], is_reward: bool) {
        let literals = [x[0], !x[0], x[1], !x[1]];
        let mut rng = rand::thread_rng();

        if is_reward {
            // FEEDBACK TIPO I (Reforça o acerto + Esquece ruído)
            for i in 0..4 {
                if literals[i] {
                    // Se o literal bate com a entrada, recompensa (inclui na regra)
                    if rng.gen_bool(0.9) { self.automata[i].reward(); }
                } else {
                    // "Esquecimento estratégico": chance baixa de soltar o literal
                    if rng.gen_bool(0.1) { self.automata[i].penalize(); }
                }
            }
        } else {
            // FEEDBACK TIPO II (Bloqueia falso positivo)
            for i in 0..4 {
                // Se a cláusula disparou errado, força a incluir o literal que era FALSO
                // Isso garante que na próxima vez ela falhe nessa entrada!
                if !literals[i] && !self.automata[i].is_included() {
                    if rng.gen_bool(0.9) { self.automata[i].reward(); }
                }
            }
        }
    }
}

fn main() {
    // Adicione `rand = "0.8"` no Cargo.toml antes de rodar!
    // Criamos 4 cláusulas (2 a favor da classe 1, 2 a favor da classe 0)
    let mut clauses = vec![
        Clause::new(1),
        Clause::new(1),
        Clause::new(1),
        Clause::new(1),
        Clause::new(-1),
        Clause::new(-1),
        Clause::new(-1),
        Clause::new(-1),
    ];

    // Tabela Verdade do XOR
    let dataset = [
        ([false, false], false),
        ([false, true], true),
        ([true, false], true),
        ([true, true], false),
    ];

    println!("Iniciando treinamento por reforço lógico (XOR)...");

    // Antes do loop de épocas, crie um contador:
    let mut streak = 0;

    // Loop de Treinamento
    for epoch in 0..50000 {
        let mut correct = 0;

        for &(x, target) in &dataset {
            // 1. Votação (Inferência)
            let mut vote_sum = 0;
            for clause in &clauses {
                if clause.evaluate(x) {
                    vote_sum += clause.polarity;
                }
            }

            let prediction = vote_sum >= 1;
            if prediction == target {
                correct += 1;
            }

            // 2. Feedback (Aprendizado)
            for clause in &mut clauses {
                let fires = clause.evaluate(x);
                
                if target {
                    // Amostra Positiva
                    if clause.polarity > 0 && fires {
                        clause.feedback(x, true);
                    } else if clause.polarity < 0 && fires {
                        clause.feedback(x, false);
                    }
                } else {
                    // Amostra Negativa
                    if clause.polarity > 0 && fires {
                        clause.feedback(x, false);
                    } else if clause.polarity < 0 && fires {
                        clause.feedback(x, true);
                    }
                }
            }
        }

        if correct == 4 {
            streak += 1;
            if streak >= 100 {
                println!("-> Convergiu com estabilidade absoluta na época {}!", epoch);
                break;
            }
        } else {
            streak = 0;
        }
    }

    // Exibe as regras lógicas aprendidas
    println!("\nRegras Lógicas Aprendidas pela IA:");
    for (idx, clause) in clauses.iter().enumerate() {
        let names = ["x0", "NOT x0", "x1", "NOT x1"];
        let active: Vec<&str> = clause.automata.iter().enumerate()
            .filter(|(_, a)| a.is_included())
            .map(|(i, _)| names[i])
            .collect();
        
        let pol = if clause.polarity > 0 { "Vota CLASSE 1" } else { "Vota CLASSE 0" };
        println!("Cláusula {} [{}]: SE ({})", idx, pol, active.join(" AND "));
    }
}
