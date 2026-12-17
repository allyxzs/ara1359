# ARA 1359 — Taller de Artesanía

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1359 logo">

> Teje un proyecto inspirado en la artesanía, hilo a hilo.

Crea proyectos inspirados en la artesanía desde tu lista: puntúa cada idea por viabilidad, ahorro de material y tiempo, suma la lista de materiales y organiza las etapas del banco en un panel de telar.

## Qué hace

- Núcleo real y comprobable — nada de marcador
- Interfaz web trilingüe (EN/PT/ES) con selector y preferencia guardada; inglés al abrir
- API JSON local y CLI con demo determinista sin conexión
- Gráfico SVG determinista generado por el propio programa

## Demo (salida real)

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

## Cómo ejecutar

```sh
make check
./bin/ara1359 demo
./bin/ara1359 plan exemplo/projetos.json
./bin/ara1359 serve   # http://127.0.0.1:13590
```

Luego abre la dirección local impresa por `serve`. Comandos: `demo`, `plan <archivo.json>`, `grafico`, `serve`, `--version`.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1359","porta":13590}`
- `GET /api/demo`
- `POST /api/plan` with the same JSON shape as `exemplo/projetos.json`

## Pruebas

```sh
make check
```

## Privacidad

Funciona solo en `127.0.0.1`, solo biblioteca estándar, cero dependencias, sin red externa, sin CDN, sin telemetría. Tus datos nunca salen de tu máquina.

## Límites honestos

Las puntuaciones y resúmenes son heurísticas simples sobre los datos que aportas; no sustituyen a un profesional, un organismo oficial ni fuentes primarias. Los datos de la demo son ficticios y fijos.

## Licencia

MIT © 2026 allyxzs
