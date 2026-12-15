//! CLI do ARA 548 — Segundo Cérebro.

use std::process::ExitCode;

use ara548::grafico::grafico_svg;
use ara548::nucleo::{analisar, Grafo};
use ara548::servidor::servir;
use ara548::{PORTA, VERSAO};

fn ajuda() {
    println!(
        "ara548 {VERSAO} — Segundo Cérebro (mapa local de notas)\n\n\
         Uso:\n  ara548 demo                      demonstração determinística offline\n\
         \x20 ara548 notas [arquivo.md]        resumo do grafo de notas\n\
         \x20 ara548 buscar <termo>            busca nas notas da demo\n\
         \x20 ara548 caminho <de> <para>       fio mais curto entre duas notas\n\
         \x20 ara548 grafico [arquivo]         gera o grafico.svg do quadro\n\
         \x20 ara548 serve [--porta N]         quadro em 127.0.0.1:{PORTA}\n\
         \x20 ara548 --version | --help"
    );
}

fn imprimir_resumo(grafo: &Grafo) {
    println!(
        "{} notas · {} fios · {} grupo(s) · densidade {:.3}",
        grafo.notas.len(),
        grafo.arestas.len(),
        grafo.componentes().len(),
        grafo.densidade()
    );
    let mut por_grau: Vec<(usize, &str)> = grafo
        .notas
        .iter()
        .enumerate()
        .map(|(i, n)| (grafo.grau(i), n.titulo.as_str()))
        .collect();
    por_grau.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    println!("Notas mais ligadas (grau):");
    for (grau, titulo) in por_grau.iter().take(5) {
        println!("  {grau}  {titulo}");
    }
    let orfas = grafo.orfas();
    println!(
        "Órfãs (sem fio nenhum): {}",
        if orfas.is_empty() {
            "nenhuma".to_string()
        } else {
            orfas.join(", ")
        }
    );
    if !grafo.quebrados.is_empty() {
        println!("Links quebrados:");
        for (de, alvo) in &grafo.quebrados {
            println!("  {de} → [[{alvo}]] (nota inexistente)");
        }
    }
    println!("Tags:");
    for (tag, n) in grafo.tags_contagem() {
        println!("  #{tag} ({n})");
    }
    println!("Fios sugeridos (similaridade de palavras e tags):");
    for (a, b, s) in grafo.sugestoes(5) {
        println!("  {a} ↔ {b}  ({s:.3})");
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") | Some("-V") => {
            println!("ara548 {VERSAO}");
            ExitCode::SUCCESS
        }
        Some("demo") => {
            println!("ARA 548 — Segundo Cérebro · demo determinística (offline)");
            let grafo = Grafo::demo();
            imprimir_resumo(&grafo);
            match grafo.caminho("Leitura ativa", "Privacidade local") {
                Some(rota) => println!("Fio mais curto: {}", rota.join(" → ")),
                None => println!("Fio mais curto: sem caminho"),
            }
            println!("Busca por \"notas\":");
            for (titulo, pontos) in grafo.buscar("notas") {
                println!("  {pontos:>2} pts  {titulo}");
            }
            ExitCode::SUCCESS
        }
        Some("notas") => {
            let grafo = match args.get(1) {
                Some(caminho) => match std::fs::read_to_string(caminho) {
                    Ok(texto) => Grafo::montar(analisar(&texto)),
                    Err(erro) => {
                        eprintln!("erro: não consegui ler {caminho}: {erro}");
                        return ExitCode::from(2);
                    }
                },
                None => Grafo::demo(),
            };
            imprimir_resumo(&grafo);
            ExitCode::SUCCESS
        }
        Some("buscar") => {
            let termo = args[1..].join(" ");
            if termo.is_empty() {
                eprintln!("uso: ara548 buscar <termo>");
                return ExitCode::from(2);
            }
            let resultados = Grafo::demo().buscar(&termo);
            if resultados.is_empty() {
                println!("nada encontrado para \"{termo}\"");
            }
            for (titulo, pontos) in resultados {
                println!("{pontos:>2} pts  {titulo}");
            }
            ExitCode::SUCCESS
        }
        Some("caminho") if args.len() >= 3 => {
            match Grafo::demo().caminho(&args[1], &args[2]) {
                Some(rota) => println!("{}", rota.join(" → ")),
                None => println!("sem caminho entre \"{}\" e \"{}\"", args[1], args[2]),
            }
            ExitCode::SUCCESS
        }
        Some("grafico") => {
            let destino = args.get(1).map(String::as_str).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                let _ = std::fs::create_dir_all(pai);
            }
            match std::fs::write(destino, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico escrito em {destino}");
                    ExitCode::SUCCESS
                }
                Err(erro) => {
                    eprintln!("erro ao escrever {destino}: {erro}");
                    ExitCode::from(2)
                }
            }
        }
        Some("serve") => {
            let porta = args
                .windows(2)
                .find(|par| par[0] == "--porta")
                .and_then(|par| par[1].parse().ok())
                .unwrap_or(PORTA);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(erro) => {
                    eprintln!("erro no servidor: {erro}");
                    ExitCode::from(2)
                }
            }
        }
        _ => {
            ajuda();
            ExitCode::SUCCESS
        }
    }
}
