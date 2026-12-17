# ARA 1359 — Ateliê de Artesanato

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1359 logo">

> Teça um projeto inspirado em artesanato, fio a fio.

Cria projetos inspirados em artesanato a partir da sua lista: pontua cada ideia por viabilidade, economia de material e tempo, soma a lista de materiais e organiza as etapas da bancada num painel de tear.

## O que faz

- Núcleo real e testável — nada de placeholder
- Interface web trilíngue (EN/PT/ES) com seletor e preferência salva; inglês ao abrir
- API JSON local e CLI com demo determinística offline
- Gráfico SVG determinístico gerado pelo próprio programa

## Demo (saída real)

```text
ARA 1359 Craft Atelier — demo (fixed fictional data, reference 2026-12-17)
- Braided wall hanging [macrame] score 95.6 bench-ready (5h)
- Patchwork tote [sewing] score 90.8 bench-ready (6h)
- Clay herb pots [ceramics] score 84.4 bench-ready (9h)
- Indigo table runner [weaving] score 81.6 bench-ready (14h)
- Carved cedar box [woodwork] score 66.6 prototype-first (22h)
Materials: cotton yarn x3, beeswax x1, brass hinge x1, cedar x1, clay x1, cork x1, driftwood x1, glaze x1, indigo dye x1, leather strap x1, linen scraps x1, wooden beads x1
Total bench time: 56h · average score 83.8
```

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Como rodar

```sh
make check
./bin/ara1359 demo
./bin/ara1359 plan exemplo/projetos.json
./bin/ara1359 serve   # http://127.0.0.1:13590
```

Depois abra o endereço local impresso pelo `serve`. Comandos: `demo`, `plan <arquivo.json>`, `grafico`, `serve`, `--version`.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1359","porta":13590}`
- `GET /api/demo`
- `POST /api/plan` with the same JSON shape as `exemplo/projetos.json`

## Testes

```sh
make check
```

## Privacidade

Roda só em `127.0.0.1`, só biblioteca padrão, zero dependências, sem rede externa, sem CDN, sem telemetria. Seus dados nunca saem da sua máquina.

## Limites honestos

Pontuações e resumos são heurísticas simples sobre os dados que você fornece; não substituem profissional, órgão oficial nem fontes primárias. Os dados da demo são fictícios e fixos.

## Licença

MIT © 2026 allyxzs
