//! Núcleo do ARA 548 — Segundo Cérebro (só biblioteca padrão).
//!
//! Formato das notas: Markdown simples. Cada `# Título` abre uma nota;
//! `[[Outra nota]]` é um fio (link) e `#etiqueta` é uma tag. A partir
//! disso o núcleo monta o grafo de verdade: grau, backlinks, órfãs,
//! componentes conexos, caminho mais curto (BFS), busca com pontuação
//! (título pesa mais), co-ocorrência de tags e sugestões de ligação por
//! similaridade de Jaccard entre palavras e tags. Sem IA, sem rede:
//! contagem e grafo, determinísticos.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

#[derive(Debug, Clone, PartialEq)]
pub struct Nota {
    pub titulo: String,
    pub corpo: String,
    pub tags: Vec<String>,
    pub links: Vec<String>,
}

impl Nota {
    pub fn palavras(&self) -> usize {
        self.corpo.split_whitespace().count()
    }
}

pub const NOTAS_DEMO: &str = include_str!("../exemplo/notas.md");

fn extrair_links(corpo: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut resto = corpo;
    while let Some(inicio) = resto.find("[[") {
        let depois = &resto[inicio + 2..];
        match depois.find("]]") {
            Some(fim) => {
                let alvo = depois[..fim].trim().to_string();
                if !alvo.is_empty() && !links.contains(&alvo) {
                    links.push(alvo);
                }
                resto = &depois[fim + 2..];
            }
            None => break,
        }
    }
    links
}

fn extrair_tags(corpo: &str) -> Vec<String> {
    let mut tags = Vec::new();
    for palavra in corpo.split_whitespace() {
        if let Some(tag) = palavra.strip_prefix('#') {
            let tag: String = tag
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                .collect::<String>()
                .to_lowercase();
            if !tag.is_empty() && !tags.contains(&tag) {
                tags.push(tag);
            }
        }
    }
    tags.sort();
    tags
}

/// Lê o Markdown: cada `# Título` (nível 1) abre uma nota nova.
pub fn analisar(texto: &str) -> Vec<Nota> {
    let mut notas: Vec<Nota> = Vec::new();
    for linha in texto.lines() {
        if let Some(titulo) = linha.strip_prefix("# ") {
            notas.push(Nota {
                titulo: titulo.trim().to_string(),
                corpo: String::new(),
                tags: Vec::new(),
                links: Vec::new(),
            });
        } else if let Some(atual) = notas.last_mut() {
            if !atual.corpo.is_empty() {
                atual.corpo.push('\n');
            }
            atual.corpo.push_str(linha);
        }
    }
    for nota in &mut notas {
        nota.corpo = nota.corpo.trim().to_string();
        nota.links = extrair_links(&nota.corpo);
        nota.tags = extrair_tags(&nota.corpo);
    }
    notas
}

fn normalizar(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
            'é' | 'ê' | 'É' | 'Ê' => 'e',
            'í' | 'Í' => 'i',
            'ó' | 'ô' | 'õ' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ü' | 'Ú' | 'Ü' => 'u',
            'ç' | 'Ç' => 'c',
            outro => outro.to_ascii_lowercase(),
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct Grafo {
    pub notas: Vec<Nota>,
    /// arestas não direcionadas (índices), sem duplicar, ordenadas
    pub arestas: Vec<(usize, usize)>,
    /// links que apontam para nota inexistente: (de, alvo)
    pub quebrados: Vec<(String, String)>,
}

impl Grafo {
    pub fn montar(notas: Vec<Nota>) -> Grafo {
        let indice: HashMap<String, usize> = notas
            .iter()
            .enumerate()
            .map(|(i, n)| (normalizar(&n.titulo), i))
            .collect();
        let mut conjunto = BTreeSet::new();
        let mut quebrados = Vec::new();
        for (i, nota) in notas.iter().enumerate() {
            for link in &nota.links {
                match indice.get(&normalizar(link)) {
                    Some(&j) if j != i => {
                        conjunto.insert((i.min(j), i.max(j)));
                    }
                    Some(_) => {}
                    None => quebrados.push((nota.titulo.clone(), link.clone())),
                }
            }
        }
        Grafo {
            notas,
            arestas: conjunto.into_iter().collect(),
            quebrados,
        }
    }

    pub fn demo() -> Grafo {
        Grafo::montar(analisar(NOTAS_DEMO))
    }

    pub fn vizinhos(&self, i: usize) -> Vec<usize> {
        let mut v: Vec<usize> = self
            .arestas
            .iter()
            .filter_map(|&(a, b)| {
                if a == i {
                    Some(b)
                } else if b == i {
                    Some(a)
                } else {
                    None
                }
            })
            .collect();
        v.sort_unstable();
        v
    }

    pub fn grau(&self, i: usize) -> usize {
        self.vizinhos(i).len()
    }

    pub fn backlinks(&self, titulo: &str) -> Vec<String> {
        self.notas
            .iter()
            .filter(|n| {
                normalizar(&n.titulo) != normalizar(titulo)
                    && n.links.iter().any(|l| normalizar(l) == normalizar(titulo))
            })
            .map(|n| n.titulo.clone())
            .collect()
    }

    pub fn orfas(&self) -> Vec<String> {
        (0..self.notas.len())
            .filter(|&i| self.grau(i) == 0)
            .map(|i| self.notas[i].titulo.clone())
            .collect()
    }

    pub fn componentes(&self) -> Vec<Vec<String>> {
        let mut vistos = vec![false; self.notas.len()];
        let mut grupos = Vec::new();
        for inicio in 0..self.notas.len() {
            if vistos[inicio] {
                continue;
            }
            let mut grupo = Vec::new();
            let mut fila = VecDeque::from([inicio]);
            vistos[inicio] = true;
            while let Some(atual) = fila.pop_front() {
                grupo.push(self.notas[atual].titulo.clone());
                for vizinho in self.vizinhos(atual) {
                    if !vistos[vizinho] {
                        vistos[vizinho] = true;
                        fila.push_back(vizinho);
                    }
                }
            }
            grupo.sort();
            grupos.push(grupo);
        }
        grupos.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
        grupos
    }

    fn indice_de(&self, titulo: &str) -> Option<usize> {
        self.notas
            .iter()
            .position(|n| normalizar(&n.titulo) == normalizar(titulo))
    }

    /// Caminho mais curto entre duas notas, seguindo os fios (BFS).
    pub fn caminho(&self, de: &str, para: &str) -> Option<Vec<String>> {
        let (origem, destino) = (self.indice_de(de)?, self.indice_de(para)?);
        let mut anterior: HashMap<usize, usize> = HashMap::new();
        let mut fila = VecDeque::from([origem]);
        anterior.insert(origem, origem);
        while let Some(atual) = fila.pop_front() {
            if atual == destino {
                break;
            }
            for vizinho in self.vizinhos(atual) {
                if !anterior.contains_key(&vizinho) {
                    anterior.insert(vizinho, atual);
                    fila.push_back(vizinho);
                }
            }
        }
        if !anterior.contains_key(&destino) {
            return None;
        }
        let mut rota = vec![destino];
        while *rota.last().unwrap() != origem {
            rota.push(anterior[rota.last().unwrap()]);
        }
        rota.reverse();
        Some(rota.into_iter().map(|i| self.notas[i].titulo.clone()).collect())
    }

    /// Busca textual: título vale 5, tag vale 3, cada ocorrência no corpo 1.
    /// Ignora acentos e caixa. Devolve (título, pontos) ordenado.
    pub fn buscar(&self, termo: &str) -> Vec<(String, u32)> {
        let agulha = normalizar(termo.trim());
        if agulha.is_empty() {
            return Vec::new();
        }
        let mut resultados: Vec<(String, u32)> = self
            .notas
            .iter()
            .filter_map(|nota| {
                let mut pontos = 0u32;
                if normalizar(&nota.titulo).contains(&agulha) {
                    pontos += 5;
                }
                if nota.tags.iter().any(|t| normalizar(t).contains(&agulha)) {
                    pontos += 3;
                }
                pontos += normalizar(&nota.corpo).matches(&agulha).count() as u32;
                (pontos > 0).then(|| (nota.titulo.clone(), pontos))
            })
            .collect();
        resultados.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        resultados
    }

    pub fn tags_contagem(&self) -> Vec<(String, usize)> {
        let mut mapa: BTreeMap<String, usize> = BTreeMap::new();
        for nota in &self.notas {
            for tag in &nota.tags {
                *mapa.entry(tag.clone()).or_default() += 1;
            }
        }
        let mut lista: Vec<_> = mapa.into_iter().collect();
        lista.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        lista
    }

    fn vocabulario(nota: &Nota) -> BTreeSet<String> {
        const PARADAS: &[&str] = &[
            "para", "com", "uma", "que", "das", "dos", "por", "sem", "cada",
            "mais", "como", "toda", "todo", "este", "esta", "isso", "são",
            "não", "aos", "nas", "nos", "pelo", "pela", "seu", "sua",
        ];
        let mut conjunto: BTreeSet<String> = normalizar(&nota.corpo)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|p| p.chars().count() >= 4 && !PARADAS.contains(p))
            .map(|p| p.to_string())
            .collect();
        for tag in &nota.tags {
            conjunto.insert(format!("#{tag}"));
        }
        conjunto
    }

    /// Sugere fios que ainda não existem: pares sem aresta com maior
    /// similaridade de Jaccard (palavras + tags). Determinístico.
    pub fn sugestoes(&self, limite: usize) -> Vec<(String, String, f64)> {
        let vocabularios: Vec<BTreeSet<String>> =
            self.notas.iter().map(Self::vocabulario).collect();
        let ligadas: BTreeSet<(usize, usize)> = self.arestas.iter().copied().collect();
        let mut pares = Vec::new();
        for i in 0..self.notas.len() {
            for j in (i + 1)..self.notas.len() {
                if ligadas.contains(&(i, j)) {
                    continue;
                }
                let intersecao = vocabularios[i].intersection(&vocabularios[j]).count();
                let uniao = vocabularios[i].union(&vocabularios[j]).count();
                if intersecao == 0 || uniao == 0 {
                    continue;
                }
                let similaridade = intersecao as f64 / uniao as f64;
                pares.push((
                    self.notas[i].titulo.clone(),
                    self.notas[j].titulo.clone(),
                    (similaridade * 1000.0).round() / 1000.0,
                ));
            }
        }
        pares.sort_by(|a, b| {
            b.2.partial_cmp(&a.2)
                .unwrap()
                .then(a.0.cmp(&b.0))
                .then(a.1.cmp(&b.1))
        });
        pares.truncate(limite);
        pares
    }

    pub fn densidade(&self) -> f64 {
        let n = self.notas.len();
        if n < 2 {
            return 0.0;
        }
        2.0 * self.arestas.len() as f64 / (n * (n - 1)) as f64
    }
}
