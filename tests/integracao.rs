use ara548::grafico::grafico_svg;
use ara548::json::resumo_json;
use ara548::nucleo::{analisar, Grafo};
use ara548::servidor::responder;

#[test]
fn demo_tem_onze_notas_e_orfas_conhecidas() {
    let grafo = Grafo::demo();
    assert_eq!(grafo.notas.len(), 11);
    assert_eq!(
        grafo.orfas(),
        vec!["Receita de bolo de fubá".to_string(), "Ideia de viagem".to_string()]
    );
    assert!(grafo.quebrados.is_empty());
}

#[test]
fn segundo_cerebro_e_o_no_central() {
    let grafo = Grafo::demo();
    let i = grafo
        .notas
        .iter()
        .position(|n| n.titulo == "Segundo cérebro")
        .unwrap();
    assert_eq!(grafo.grau(i), 4);
    assert!((0..grafo.notas.len()).all(|j| grafo.grau(j) <= grafo.grau(i)));
    assert!(grafo
        .backlinks("Segundo cérebro")
        .contains(&"Zettelkasten".to_string()));
}

#[test]
fn caminho_mais_curto_segue_os_fios() {
    let grafo = Grafo::demo();
    let rota = grafo.caminho("Leitura ativa", "Privacidade local").unwrap();
    assert_eq!(rota.first().unwrap(), "Leitura ativa");
    assert_eq!(rota.last().unwrap(), "Privacidade local");
    assert!(rota.len() <= 5);
    // Órfã não tem caminho para ninguém.
    assert!(grafo.caminho("Receita de bolo de fubá", "Projeto ARA").is_none());
    // Acentos e caixa não importam.
    assert!(grafo.caminho("leitura ativa", "PRIVACIDADE LOCAL").is_some());
}

#[test]
fn busca_pontua_titulo_tag_e_corpo() {
    let grafo = Grafo::demo();
    let resultados = grafo.buscar("notas");
    assert!(!resultados.is_empty());
    // Ordenado por pontos, do maior para o menor.
    assert!(resultados.windows(2).all(|par| par[0].1 >= par[1].1));
    assert!(grafo.buscar("xilofone").is_empty());
    // Busca sem acento acha "memória" via tag/corpo.
    assert!(!grafo.buscar("memoria").is_empty());
}

#[test]
fn parser_extrai_links_tags_e_quebrados() {
    let notas = analisar("# A\nLiga com [[B]] e [[Fantasma]]. #um #dois\n\n# B\nVolta para [[A]]. #um\n");
    assert_eq!(notas.len(), 2);
    assert_eq!(notas[0].links, vec!["B".to_string(), "Fantasma".to_string()]);
    assert_eq!(notas[0].tags, vec!["dois".to_string(), "um".to_string()]);
    let grafo = Grafo::montar(notas);
    assert_eq!(grafo.arestas.len(), 1);
    assert_eq!(grafo.quebrados.len(), 1);
    assert_eq!(grafo.componentes().len(), 1);
}

#[test]
fn sugestoes_nao_repetem_fio_existente() {
    let grafo = Grafo::demo();
    let ligadas: Vec<(String, String)> = grafo
        .arestas
        .iter()
        .map(|&(a, b)| (grafo.notas[a].titulo.clone(), grafo.notas[b].titulo.clone()))
        .collect();
    for (a, b, s) in grafo.sugestoes(5) {
        assert!(s > 0.0 && s <= 1.0);
        assert!(!ligadas.contains(&(a.clone(), b.clone())));
        assert!(!ligadas.contains(&(b, a)));
    }
}

#[test]
fn grafico_e_json_deterministicos() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("11 notas"));
    let json = resumo_json(&Grafo::demo());
    assert!(json.contains("\"Segundo cérebro\""));
    assert_eq!(json, resumo_json(&Grafo::demo()));
}

#[test]
fn servidor_responde_rotas() {
    let (status, _, corpo) = responder("/api/health");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ok\":true"));
    let (status, _, corpo) = responder("/");
    assert_eq!(status, 200);
    assert!(corpo.contains("Segundo Cérebro"));
    let (status, _, corpo) = responder("/api/buscar?q=notas");
    assert_eq!(status, 200);
    assert!(corpo.contains("resultados"));
    let (status, _, corpo) =
        responder("/api/caminho?de=Leitura%20ativa&para=Privacidade%20local");
    assert_eq!(status, 200);
    assert!(corpo.contains("Leitura ativa"));
    assert_eq!(responder("/nada").0, 404);
}
