# ARA 1507 · Overtime Calculator

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1507 Overtime Calculator demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1507 logo" width="96" align="left">

**Un reloj de turno para horas extra, recargo nocturno y dominical.**

ARA 1507 convierte salario y horas de turno en dinero: valor de la hora, horas extra al +50% y +100% (valor completo de la hora), recargo nocturno (+20% extra) y dominical (+100% extra), total de recargos y bruto estimado. Todo se ejecuta en tu máquina: sin cuenta, sin telemetría, sin red externa, cero dependencias (solo biblioteca estándar de Rust, sin crates externas).

<br clear="left">

![ARA 1507 interface](assets/print.png)

## Qué hace

- **Valor de la hora** — salario mensual dividido por las horas mensuales (220 por defecto, el divisor clásico de la jornada de 44h).
- **Cuatro categorías de recargo** — hora extra 50%, hora extra 100%, nocturno y dominical, cada una con horas, multiplicador y valor.
- **Bruto estimado** — salario más recargos, con el peso de los recargos en el total y alerta por exceso de horas extra.
- **Reloj trilingüe** — interfaz completa en inglés (predeterminado), portugués y español, con selector EN/PT/ES visible y preferencia guardada en `localStorage`. El héroe es la esfera naranja en degradado cónico.

![Gráfico generado por el propio agente desde la demo](assets/grafico.svg)

## Ejemplo real (demo determinista)

```console
$ ./bin/ara1507 demo
{
  "hourlyRate": 20,
  "overtime50Value": 480,
  "overtime100Value": 240,
  "nightPremium": 80,
  "sundayPremium": 160,
  "totalExtra": 960,
  "grossEstimate": 5360,
  "extraShare": 17.91,
  "flags": [
    "night_work",
    "sunday_work"
  ],
  "rows": [
    {
      "category": "overtime50",
      "hours": 16,
      "multiplier": 1.50,
      "value": 480
    },
    {
      "category": "overtime100",
      "hours": 6,
      "multiplier": 2,
      "value": 240
    },
    {
      "category": "night",
      "hours": 20,
      "multiplier": 0.20,
      "value": 80
    },
    {
      "category": "sunday",
      "hours": 8,
      "multiplier": 1,
      "value": 160
    }
  ]
}
```

## Cómo ejecutar

```console
./bin/ara1507 demo                     # demo offline determinista (datos ficticios)
./bin/ara1507 calc exemplo/shifts.json       # analiza tu propio archivo JSON
./bin/ara1507 grafico assets/grafico.svg
./bin/ara1507 serve                    # http://127.0.0.1:15070
make check                           # pruebas + diff del gráfico + demo + ejemplo
```
Requiere a Rust toolchain (cargo, no external crates). Cero dependencias — solo biblioteca estándar.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1507","porta":15070}`
- `GET /api/demo` → el resultado de la demo determinista en JSON
- `POST /api/calc` → envía el mismo formato JSON de `exemplo/shifts.json` y recibe el análisis

## Pruebas

`make check` ejecuta la suite completa en una copia limpia: cálculos del
núcleo, validación, demo determinista, diff byte a byte del gráfico, el
archivo de ejemplo y las comprobaciones trilingües (mismo conjunto de claves
i18n en EN/PT/ES, selector visible, preferencia guardada, tres README enlazados).

## Privacidad

Todo se ejecuta en tu máquina. El servidor escucha solo en
`127.0.0.1:15070`; no hay cuenta, telemetría, CDN ni llamadas de red externa.
Tus números nunca salen de la computadora.

## Límites honestos

**Aviso honesto: esta es una herramienta educativa de planificación, no es asesoramiento legal y no sustituye a un abogado, contador u organismo oficial.** Las categorías se suman tal como se ingresan — no cargues la misma hora en dos categorías salvo que tu acuerdo realmente pague ambas. No calcula reflejos en el descanso semanal, impuestos ni descuentos; los convenios colectivos pueden fijar recargos mayores.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
