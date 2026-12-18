# ARA 1779 — Caderno de Decisões do Árbitro

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1779 demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1779 logo">

> Posicionamento, sinais e controle do jogo — revisados com calma depois do apito.

Local e privado: roda só em `127.0.0.1:17790`, apenas biblioteca padrão, zero dependências, sem telemetria, nada sai da sua máquina. A interface e esta documentação são trilíngues — inglês principal, com português e espanhol (seletor na página, preferência salva localmente).

## O que faz

- Nota de posição por lance a partir da distância (faixa ideal 12–18 m) e do ângulo de visão (ideal 30–60°).
- Cartões mostrados e índice de controle combinando posicionamento e concentração de cartões.
- Alertas para julgamentos de longe e sequências de cartões que indicam jogo esquentando.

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

## Como rodar

```console
./bin/ara1779 serve
./bin/ara1779 analyze exemplo/lances.json
./bin/ara1779 grafico assets/grafico.svg
```

Depois abra http://127.0.0.1:17790 — inglês por padrão, seletor EN/PT/ES no topo.

## API

`GET /api/health` → `{"ok":true,"agente":"ara1779","porta":17790}` · `GET /api/demo` → resultado da demo · `POST /api/analyze` com o JSON de `exemplo/lances.json` → cartões, linhas e códigos de alerta.

## Testes

`make check` roda a suíte de testes (núcleo, API HTTP, dicionários trilíngues da página e links dos READMEs), confere `assets/grafico.svg` byte a byte contra o comando `grafico` e roda a demo e o comando principal no arquivo de exemplo.

## Privacidade

Sem contas, sem nuvem, sem requisições externas. Sua entrada fica na página/CLI nesta máquina; a única preferência salva é o idioma da interface em `localStorage`.

## Limites honestos

As notas são uma heurística de autoavaliação a partir das suas anotações, não uma avaliação oficial nem referência das Leis do Jogo. Siga sempre as leis, diretrizes e avaliações atuais da sua federação.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
