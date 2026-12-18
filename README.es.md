# ARA 1439 — Star Life Cycle

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

> Explorador de evolución estelar y del diagrama HR: un control de masa, una vida entera.

La interfaz web es totalmente trilingüe (EN por defecto, PT, ES), con selector visible y preferencia guardada.

## Qué hace

- Solo desde la masa: luminosidad (L∝M³·⁵), radio, temperatura vía Stefan–Boltzmann, clase espectral O–M.
- Vida en la secuencia principal t≈10 Gaños·M⁻²·⁵, etapas de la vida y destino final (enana marrón → agujero negro).
- Tablero del diagrama HR con control logarítmico de masa y un anillo marcando tu estrella en la secuencia principal.

![print](assets/print.png)

## Demo (determinista, sin conexión)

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

## Gráfico generado por el propio código

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

Rust (stable), zero external crates. Compila con cargo en la primera ejecución.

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
| `GET /api/demo` | Sol + puntos de la secuencia principal en el HR |
| `POST /api/star` | `{mass}` (masas solares) → perfil completo + etapas |

## Pruebas

La cobertura trilingüe está probada: la página servida trae los diccionarios EN/PT/ES con las mismas claves, y los tres README existen y se enlazan.

```console
make check
```

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:14390`, sin red externa, sin CDN, sin telemetría, solo biblioteca estándar, cero dependencias.

## Límites honestos

- Leyes de escala de libro de texto para aprender; las estrellas reales varían con composición, rotación y binaridad.
- Las fracciones de tiempo de las etapas son una aproximación didáctica, no modelos estelares.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
