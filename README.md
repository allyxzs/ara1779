# ARA 1779 — Referee Decision Notebook

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1779 demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1779 logo">

> Positioning, signals and match control — reviewed calmly after the whistle.

Local and private: it runs only on `127.0.0.1:17790`, standard library only, zero dependencies, no telemetry, nothing leaves your machine. The interface and this documentation are trilingual — English first, with Portuguese and Spanish (selector in the page, preference saved locally).

## What it does

- Position score per incident from distance (ideal band 12–18 m) and viewing angle (ideal 30–60°).
- Cards shown and a match-control index blending positioning with card clustering.
- Warnings for far-away judgements and card clusters that signal a heating match.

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

## Run it

```console
./bin/ara1779 serve
./bin/ara1779 analyze exemplo/lances.json
./bin/ara1779 grafico assets/grafico.svg
```

Then open http://127.0.0.1:17790 — English by default, EN/PT/ES selector in the header.

## API

`GET /api/health` → `{"ok":true,"agente":"ara1779","porta":17790}` · `GET /api/demo` → demo result · `POST /api/analyze` with the JSON shape from `exemplo/lances.json` → cards, rows and warning codes.

## Tests

`make check` runs the test suite (core math, HTTP API, trilingual page dictionaries and README links), verifies `assets/grafico.svg` byte-for-byte against the `grafico` command, and runs the demo plus the main command on the example file.

## Privacy

No accounts, no cloud, no external requests. Your input stays in the page/CLI on this machine; the only stored preference is the interface language in `localStorage`.

## Honest limits

Scores are a self-review heuristic from your own notes, not an official assessment and not a Laws of the Game reference. Always follow your federation's current laws, directives and assessor feedback.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
