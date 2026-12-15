//! JSON mínimo escrito à mão (escapar strings e montar o resumo do grafo).

use crate::nucleo::Grafo;

pub fn escapar(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

fn lista_textos(itens: &[String]) -> String {
    let dentro: Vec<String> = itens.iter().map(|i| format!("\"{}\"", escapar(i))).collect();
    format!("[{}]", dentro.join(","))
}

/// Posições determinísticas no quadro (espiral dourada), para a UI e o gráfico.
pub fn posicoes(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let angulo = i as f64 * 2.399_963; // ângulo dourado
            let raio = 0.13 + 0.34 * ((i as f64 + 0.5) / n.max(1) as f64).sqrt();
            (
                (0.5 + raio * angulo.cos() * 1.25).clamp(0.07, 0.93),
                (0.5 + raio * angulo.sin()).clamp(0.1, 0.9),
            )
        })
        .collect()
}

pub fn resumo_json(grafo: &Grafo) -> String {
    let pos = posicoes(grafo.notas.len());
    let notas: Vec<String> = grafo
        .notas
        .iter()
        .enumerate()
        .map(|(i, nota)| {
            format!(
                "{{\"titulo\":\"{}\",\"corpo\":\"{}\",\"tags\":{},\"links\":{},\
                 \"grau\":{},\"palavras\":{},\"x\":{:.3},\"y\":{:.3},\"backlinks\":{}}}",
                escapar(&nota.titulo),
                escapar(&nota.corpo),
                lista_textos(&nota.tags),
                lista_textos(&nota.links),
                grafo.grau(i),
                nota.palavras(),
                pos[i].0,
                pos[i].1,
                lista_textos(&grafo.backlinks(&nota.titulo)),
            )
        })
        .collect();
    let arestas: Vec<String> = grafo
        .arestas
        .iter()
        .map(|(a, b)| format!("[{a},{b}]"))
        .collect();
    let sugestoes: Vec<String> = grafo
        .sugestoes(5)
        .iter()
        .map(|(a, b, s)| {
            format!(
                "{{\"de\":\"{}\",\"para\":\"{}\",\"similaridade\":{s:.3}}}",
                escapar(a),
                escapar(b)
            )
        })
        .collect();
    let tags: Vec<String> = grafo
        .tags_contagem()
        .iter()
        .map(|(t, n)| format!("{{\"tag\":\"{}\",\"notas\":{n}}}", escapar(t)))
        .collect();
    format!(
        "{{\"notas\":[{}],\"arestas\":[{}],\"orfas\":{},\"componentes\":{},\
         \"densidade\":{:.3},\"sugestoes\":[{}],\"tags\":[{}],\"quebrados\":{}}}",
        notas.join(","),
        arestas.join(","),
        lista_textos(&grafo.orfas()),
        grafo.componentes().len(),
        grafo.densidade(),
        sugestoes.join(","),
        tags.join(","),
        grafo.quebrados.len(),
    )
}
