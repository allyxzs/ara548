//! grafico.svg gerado pelo próprio código: o quadro de barbante da demo.

use crate::json::{escapar, posicoes};
use crate::nucleo::Grafo;

pub fn grafico_svg() -> String {
    let grafo = Grafo::demo();
    let (larg, alt) = (820.0, 520.0);
    let pos = posicoes(grafo.notas.len());
    let ponto = |i: usize| (60.0 + pos[i].0 * (larg - 120.0), 80.0 + pos[i].1 * (alt - 150.0));
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{larg}\" height=\"{alt}\" \
         viewBox=\"0 0 {larg} {alt}\" font-family=\"sans-serif\">\n"
    ));
    s.push_str(&format!(
        "<rect width=\"{larg}\" height=\"{alt}\" fill=\"#c89b6a\"/>\n\
         <rect x=\"14\" y=\"14\" width=\"{}\" height=\"{}\" fill=\"#d9ae7c\" \
         stroke=\"#8a5a2b\" stroke-width=\"10\"/>\n",
        larg - 28.0,
        alt - 28.0
    ));
    s.push_str(
        "<text x=\"34\" y=\"52\" font-size=\"21\" font-weight=\"bold\" fill=\"#4a2f14\">\
         ARA 548 — mapa de notas da demo (fio = link)</text>\n",
    );
    for &(a, b) in &grafo.arestas {
        let (x1, y1) = ponto(a);
        let (x2, y2) = ponto(b);
        let (mx, my) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0 + 26.0); // fio cede no meio
        s.push_str(&format!(
            "<path d=\"M{x1:.0},{y1:.0} Q{mx:.0},{my:.0} {x2:.0},{y2:.0}\" \
             fill=\"none\" stroke=\"#b00020\" stroke-width=\"2\"/>\n"
        ));
    }
    for (i, nota) in grafo.notas.iter().enumerate() {
        let (x, y) = ponto(i);
        let raio = 13.0 + grafo.grau(i) as f64 * 3.0;
        s.push_str(&format!(
            "<circle cx=\"{x:.0}\" cy=\"{y:.0}\" r=\"{raio:.0}\" fill=\"#fff8dc\" \
             stroke=\"#8a5a2b\" stroke-width=\"2\"/>\n\
             <circle cx=\"{x:.0}\" cy=\"{:.0}\" r=\"4\" fill=\"#b00020\"/>\n\
             <text x=\"{x:.0}\" y=\"{:.0}\" font-size=\"11.5\" text-anchor=\"middle\" \
             fill=\"#333\">{}</text>\n",
            y - raio + 2.0,
            y + raio + 15.0,
            escapar(&nota.titulo),
        ));
    }
    s.push_str(&format!(
        "<text x=\"34\" y=\"{}\" font-size=\"13\" fill=\"#4a2f14\">{} notas · {} fios · \
         {} órfãs · densidade {:.3}</text>\n</svg>\n",
        alt - 30.0,
        grafo.notas.len(),
        grafo.arestas.len(),
        grafo.orfas().len(),
        grafo.densidade(),
    ));
    s
}
