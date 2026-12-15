//! Servidor local do ARA 548 — só 127.0.0.1:5480, TcpListener da stdlib.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::json::{escapar, resumo_json};
use crate::nucleo::Grafo;
use crate::web::PAGINA;
use crate::{PORTA, VERSAO};

fn decodificar_url(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut saida = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                saida.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(b) => {
                        saida.push(b);
                        i += 3;
                    }
                    Err(_) => {
                        saida.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                saida.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&saida).into_owned()
}

fn parametro(query: &str, nome: &str) -> String {
    for par in query.split('&') {
        if let Some((chave, valor)) = par.split_once('=') {
            if chave == nome {
                return decodificar_url(valor);
            }
        }
    }
    String::new()
}

/// Responde a uma requisição GET; separado para ser testável sem socket.
pub fn responder(rota: &str) -> (u16, &'static str, String) {
    let (caminho, query) = rota.split_once('?').unwrap_or((rota, ""));
    let grafo = Grafo::demo();
    match caminho {
        "/" => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        "/api/health" => (
            200,
            "application/json; charset=utf-8",
            format!(
                "{{\"ok\":true,\"agente\":\"ara548\",\"versao\":\"{VERSAO}\",\"porta\":{PORTA}}}"
            ),
        ),
        "/api/demo" => (200, "application/json; charset=utf-8", resumo_json(&grafo)),
        "/api/buscar" => {
            let termo = parametro(query, "q");
            let itens: Vec<String> = grafo
                .buscar(&termo)
                .iter()
                .map(|(titulo, pontos)| {
                    format!("{{\"titulo\":\"{}\",\"pontos\":{pontos}}}", escapar(titulo))
                })
                .collect();
            (
                200,
                "application/json; charset=utf-8",
                format!(
                    "{{\"termo\":\"{}\",\"resultados\":[{}]}}",
                    escapar(&termo),
                    itens.join(",")
                ),
            )
        }
        "/api/caminho" => {
            let (de, para) = (parametro(query, "de"), parametro(query, "para"));
            let corpo = match grafo.caminho(&de, &para) {
                Some(rota) => {
                    let itens: Vec<String> =
                        rota.iter().map(|t| format!("\"{}\"", escapar(t))).collect();
                    format!("{{\"caminho\":[{}]}}", itens.join(","))
                }
                None => "{\"caminho\":null}".to_string(),
            };
            (200, "application/json; charset=utf-8", corpo)
        }
        _ => (
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota desconhecida\"}".to_string(),
        ),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 548 — Segundo Cérebro em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        let mut fluxo = match fluxo {
            Ok(f) => f,
            Err(_) => continue,
        };
        let mut buffer = [0u8; 8192];
        let lidos = fluxo.read(&mut buffer).unwrap_or(0);
        let pedido = String::from_utf8_lossy(&buffer[..lidos]);
        let rota = pedido
            .lines()
            .next()
            .and_then(|linha| linha.split_whitespace().nth(1))
            .unwrap_or("/")
            .to_string();
        let (status, tipo, corpo) = responder(&rota);
        let motivo = if status == 200 { "OK" } else { "Not Found" };
        let resposta = format!(
            "HTTP/1.1 {status} {motivo}\r\nContent-Type: {tipo}\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
            corpo.len()
        );
        let _ = fluxo.write_all(resposta.as_bytes());
    }
    Ok(())
}
