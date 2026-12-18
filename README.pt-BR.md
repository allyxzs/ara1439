# ARA 1439 — Star Life Cycle

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Explorador de evolução estelar e do diagrama HR: um controle de massa, uma vida inteira.

A interface web é totalmente trilíngue (EN padrão, PT, ES), com seletor visível e preferência salva.

## O que faz

- Só da massa: luminosidade (L∝M³·⁵), raio, temperatura via Stefan–Boltzmann, classe espectral O–M.
- Tempo de vida na sequência principal t≈10 Ganos·M⁻²·⁵, fases da vida e destino final (anã marrom → buraco negro).
- Quadro do diagrama HR com controle logarítmico de massa e um anel marcando sua estrela na sequência principal.

![print](assets/print.png)

## Demo (determinística, offline)

```console
$ ./bin/ara1439 demo
Star Life Cycle — demo (2026-12-18)
    0.10 M☉  class M     1935 K  L     0.0003  life 3162.2777 Gyr  -> helium-white-dwarf
    0.30 M☉  class M     3261 K  L     0.0148  life  202.8602 Gyr  -> helium-white-dwarf
    0.50 M☉  class K     4157 K  L     0.0884  life   56.5685 Gyr  -> carbon-oxygen-white-dwarf
    0.80 M☉  class K     5197 K  L     0.4579  life   17.4693 Gyr  -> carbon-oxygen-white-dwarf
    1.00 M☉  class G     5778 K  L     1.0000  life   10.0000 Gyr  -> carbon-oxygen-white-dwarf
    1.50 M☉  class F     7005 K  L     4.1335  life    3.6289 Gyr  -> carbon-oxygen-white-dwarf
  …
```

## Gráfico gerado pelo próprio código

![grafico](assets/grafico.svg)

## Como rodar

Rust (stable), zero external crates. Compila com cargo na primeira execução.

```console
./bin/ara1439 demo
./bin/ara1439 star exemplo/estrela.json
./bin/ara1439 grafico assets/grafico.svg
./bin/ara1439 serve        # http://127.0.0.1:14390
make check
```

## API local

| Route | Description |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1439","porta":14390}` |
| `GET /api/demo` | Sol + pontos da sequência principal no HR |
| `POST /api/star` | `{mass}` (massas solares) → perfil completo + fases |

## Testes

A cobertura trilíngue é testada: a página servida traz os dicionários EN/PT/ES com as mesmas chaves, e os três READMEs existem e se linkam.

```console
make check
```

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:14390`, sem rede externa, sem CDN, sem telemetria, só biblioteca padrão, zero dependências.

## Limites honestos

- Leis de escala de livro-texto para aprender; estrelas reais variam com composição, rotação e binaridade.
- As frações de tempo das fases são uma aproximação didática, não modelos estelares.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
