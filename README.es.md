# ARA 1779 — Cuaderno de Decisiones del Árbitro

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1779 demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1779 logo">

> Posicionamiento, señales y control del partido — revisados con calma tras el silbato.

Local y privado: corre solo en `127.0.0.1:17790`, solo biblioteca estándar, cero dependencias, sin telemetría, nada sale de tu máquina. La interfaz y esta documentación son trilingües — inglés principal, con portugués y español (selector en la página, preferencia guardada localmente).

## Qué hace

- Nota de posición por jugada desde la distancia (banda ideal 12–18 m) y el ángulo de visión (ideal 30–60°).
- Tarjetas mostradas e índice de control combinando posicionamiento y concentración de tarjetas.
- Alertas por juicios desde lejos y rachas de tarjetas que indican un partido calentándose.

![ARA 1779 print](assets/print.png)

![ARA 1779 chart](assets/grafico.svg)

## Demo

```console
$ ./bin/ara1779 demo
ARA 1779 — Referee Decision Notebook (demo, fixed offline data)
incidents: 5
avg_position: 91 / 100
cards_shown: 3
control_index: 91 / 100
- 12' foul | free kick | 14 m | 100 / 100
- 34' foul | yellow | 16 m | 100 / 100
- 58' handball | penalty | 21 m | 70 / 100
- 77' dissent | yellow | 9 m | 86 / 100
- 88' foul | red | 13 m | 100 / 100
```

## Cómo ejecutarlo

```console
./bin/ara1779 serve
./bin/ara1779 analyze exemplo/lances.json
./bin/ara1779 grafico assets/grafico.svg
```

Luego abre http://127.0.0.1:17790 — inglés por defecto, selector EN/PT/ES en el encabezado.

## API

`GET /api/health` → `{"ok":true,"agente":"ara1779","porta":17790}` · `GET /api/demo` → resultado de la demo · `POST /api/analyze` con el JSON de `exemplo/lances.json` → tarjetas, filas y códigos de alerta.

## Pruebas

`make check` ejecuta la suite de pruebas (núcleo, API HTTP, diccionarios trilingües de la página y enlaces de los README), verifica `assets/grafico.svg` byte a byte contra el comando `grafico` y corre la demo y el comando principal sobre el archivo de ejemplo.

## Privacidad

Sin cuentas, sin nube, sin peticiones externas. Tu entrada queda en la página/CLI de esta máquina; la única preferencia guardada es el idioma de la interfaz en `localStorage`.

## Límites honestos

Las notas son una heurística de autoevaluación desde tus apuntes, no una evaluación oficial ni referencia de las Reglas de Juego. Sigue siempre las reglas, directrices y evaluaciones actuales de tu federación.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
