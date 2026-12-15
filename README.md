# ARA 548 — Segundo Cérebro

![Demonstração do ARA 548: quadro de cortiça com notas ligadas por barbante e o caminho mais curto acendendo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 548: quadro de cortiça com três notas ligadas por barbante vermelho">

**Suas notas num quadro de cortiça: cada papel é uma ideia, cada barbante vermelho é um link.**

Agente de domínio da família ARA (5xx). Local e privado: Rust só com a
biblioteca padrão, sem conta, sem nuvem e sem IA fingida — o mapa é
contagem e grafo sobre um arquivo Markdown seu. A interface é um objeto:
notas alfinetadas num quadro de cortiça, ligadas por fios que cedem no
meio, com ficha de leitura ao lado.

## O que ele faz de verdade

O formato é Markdown simples: cada `# Título` abre uma nota, `[[Outra
nota]]` é um fio e `#etiqueta` é uma tag (veja `exemplo/notas.md`). A
partir disso o núcleo monta o grafo e responde:

- **grau e backlinks** de cada nota (quem aponta para ela);
- **notas órfãs** (sem fio nenhum) e **links quebrados** (apontando para
  nota que não existe);
- **componentes conexos** e **densidade** do mapa;
- **caminho mais curto** entre duas notas, seguindo os fios (BFS);
- **busca pontuada** — título vale 5, tag vale 3, cada ocorrência no
  corpo vale 1 — ignorando acentos e caixa;
- **sugestões de fio**: pares ainda não ligados com maior similaridade de
  Jaccard entre palavras e tags. É estatística simples, não IA: você
  decide se o fio faz sentido.

## Demonstração (determinística, offline)

```console
$ ./bin/ara548 demo
ARA 548 — Segundo Cérebro · demo determinística (offline)
11 notas · 8 fios · 3 grupo(s) · densidade 0.145
Notas mais ligadas (grau):
  4  Segundo cérebro
  2  Privacidade local
  2  Projeto ARA
  2  Revisão semanal
  2  Zettelkasten
Órfãs (sem fio nenhum): Receita de bolo de fubá, Ideia de viagem
Tags:
  #notas (4)
  #ara (2)
  ...
Fios sugeridos (similaridade de palavras e tags):
  Zettelkasten ↔ Revisão semanal  (0.125)
  Segundo cérebro ↔ Leitura ativa  (0.103)
  ...
Fio mais curto: Leitura ativa → Zettelkasten → Segundo cérebro → Privacidade local
Busca por "notas":
   6 pts  Revisão semanal
   5 pts  Segundo cérebro
   4 pts  Leitura ativa
   4 pts  Zettelkasten
   1 pts  Mapa de barbante
```

![Print do quadro de cortiça com as notas da demo](assets/print.png)

![Gráfico do quadro gerado pelo próprio código](assets/grafico.svg)

O `grafico.svg` é gerado pelo próprio código (`./bin/ara548 grafico`),
com as notas na mesma espiral dourada da interface, e é determinístico
byte a byte — o CI confere com `diff`.

## Como rodar

Requer Rust (cargo). Nenhuma crate externa.

```bash
./bin/ara548 demo                                   # demonstração offline
./bin/ara548 notas exemplo/notas.md                 # resumo do seu arquivo de notas
./bin/ara548 buscar memoria                         # busca (sem acento também acha)
./bin/ara548 caminho "Leitura ativa" "Privacidade local"
./bin/ara548 grafico                                # regenera assets/grafico.svg
./bin/ara548 serve                                  # quadro em http://127.0.0.1:5480
make test                                           # suíte de testes
```

O lançador `bin/ara548` compila o binário release na primeira vez e
reaproveita depois.

## Interface web

`./bin/ara548 serve` sobe **só em `127.0.0.1:5480`**: o quadro de cortiça
com as 11 notas da demo alfinetadas e ligadas por barbante. Clicar numa
nota acende os fios dela e abre a ficha (corpo, tags, fios que saem e
backlinks clicáveis); a busca destaca as notas encontradas; "seguir o
fio" traça em roxo tracejado o caminho mais curto entre duas notas. Sem
CDN e sem fonte externa.

## API JSON local

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ara548", ...}` |
| `GET /api/demo` | notas (com posição no quadro), arestas, órfãs, sugestões, tags |
| `GET /api/buscar?q=notas` | resultados pontuados da busca |
| `GET /api/caminho?de=...&para=...` | fio mais curto entre duas notas (ou `null`) |

## Testes

```bash
cargo test
```

Cobrem o parser (links, tags, quebrados), o grafo da demo (11 notas, 2
órfãs conhecidas, nó central), caminho mais curto (incluindo órfã sem
caminho e busca sem acento), pontuação da busca, sugestões que não
repetem fio existente, gráfico/JSON determinísticos e as rotas do
servidor.

## Privacidade

Suas notas moram num arquivo Markdown seu e nunca saem da máquina: o
servidor escuta só em `127.0.0.1`, não há telemetria, conta ou
dependência externa.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
