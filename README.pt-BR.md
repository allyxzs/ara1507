# ARA 1507 · Overtime Calculator

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1507 Overtime Calculator demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1507 logo" width="96" align="left">

**Um relógio de turno para hora extra, adicional noturno e de domingo.**

O ARA 1507 transforma salário e horas de turno em dinheiro: valor da hora, hora extra a +50% e +100% (valor cheio da hora), adicional noturno (+20% extra) e de domingo (+100% extra), total de adicionais e bruto estimado. Tudo roda na sua máquina: sem conta, sem telemetria, sem rede externa, zero dependências (só biblioteca padrão do Rust, sem crates externas).

<br clear="left">

![ARA 1507 interface](assets/print.png)

## O que faz

- **Valor da hora** — salário mensal dividido pelas horas mensais (220 por padrão, o divisor clássico da jornada de 44h).
- **Quatro categorias de adicional** — hora extra 50%, hora extra 100%, noturno e domingo, cada uma com horas, multiplicador e valor.
- **Bruto estimado** — salário mais adicionais, com o peso dos adicionais no total e alerta para excesso de horas extras.
- **Relógio trilíngue** — interface completa em inglês (padrão), português e espanhol, com seletor EN/PT/ES visível e preferência salva em `localStorage`. O herói é o mostrador laranja em gradiente cônico.

![Gráfico gerado pelo próprio agent a partir da demo](assets/grafico.svg)

## Exemplo real (demo determinística)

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

## Como rodar

```console
./bin/ara1507 demo                     # demo offline determinística (dados fictícios)
./bin/ara1507 calc exemplo/shifts.json       # analisa seu próprio arquivo JSON
./bin/ara1507 grafico assets/grafico.svg
./bin/ara1507 serve                    # http://127.0.0.1:15070
make check                           # testes + diff do gráfico + demo + exemplo
```
Requer a Rust toolchain (cargo, no external crates). Zero dependências — só biblioteca padrão.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1507","porta":15070}`
- `GET /api/demo` → o resultado da demo determinística em JSON
- `POST /api/calc` → envie o mesmo formato JSON de `exemplo/shifts.json` e receba a análise

## Testes

`make check` roda a suíte completa numa cópia limpa: cálculos do núcleo,
validação, demo determinística, diff byte a byte do gráfico, o arquivo de
exemplo e as checagens trilíngues (mesmo conjunto de chaves i18n em EN/PT/ES,
seletor visível, preferência salva, três READMEs linkados).

## Privacidade

Tudo roda na sua máquina. O servidor escuta só em
`127.0.0.1:15070`; não há conta, telemetria, CDN nem chamada de rede externa.
Seus números nunca saem do computador.

## Limites honestos

**Ressalva honesta: esta é uma ferramenta educacional de planejamento, não é aconselhamento jurídico e não substitui advogado, contador ou órgão oficial.** As categorias são somadas exatamente como informadas — não lance a mesma hora em duas categorias, salvo se seu acordo realmente paga as duas. Não calcula reflexo no DSR, impostos nem descontos; convenções coletivas podem prever adicionais maiores.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
