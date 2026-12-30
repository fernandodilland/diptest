# diptest

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![crates.io downloads](https://img.shields.io/crates/d/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![docs.rs](https://img.shields.io/docsrs/diptest?style=social&logo=docsdotrs)](https://docs.rs/diptest)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/diptest/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/diptest/actions/workflows/ci.yml)

O dip test de Hartigan: estes números têm um só pico, ou mais?

Os tempos com e sem cache, ou de dois tipos de núcleo do processador, têm dois picos. A média cai entre eles, onde
não há quase nada, e nada avisa sobre isso. Este crate avisa, sem supor nenhuma forma.

É uma implementação independente, escrita a partir da definição do teste. Não tem relação com os pacotes de mesmo
nome para [R](https://github.com/mmaechler/diptest) e [Python](https://github.com/RUrlus/diptest).

## Uso

```sh
cargo add diptest
```

```rust
let test = diptest::diptest(&times)?;
if test.p_value < 0.05 {
    println!("more than one peak; the main one is {:?}", test.peak);
}
```

`dip` é o quanto os dados estão longe de ter um só pico, de 0 a 0,25. `p_value` é com que frequência dados uniformes,
que têm um só pico, ficariam assim por acaso. `peak` é onde está o pico principal.

Estes são os tempos de 200 requisições, em que uma em cada quatro não estava no cache
([latency.rs](../examples/latency.rs)):

```text
average: 1.20 ms, and 18 of 200 are closer than 0.05 ms to it
dip = 0.0421, p = 0.0117, n = 200
more than one peak; the main one: 0.92 to 1.05 ms
```

Ele não tem dependências. 1.000 números levam 0,05 ms, e 1.000.000 levam 0,1 s.

## Antes de usar

- Ele não conta os picos nem diz onde separar os dados.
- Dois picos próximos, ou um muito pequeno, parecem um só. Se ele não encontra nada, isso não prova que haja apenas
  um. Quando 35% dos tempos são 8% mais lentos, com um ruído de 1,2%, ele avisa em 64% das listas de 30 tempos, e em
  99% das de 100.
- **Dados arredondados parecem ter muitos picos**, um em cada valor. Com 100 valores de forma normal, arredondados em
  passos de um quinto do desvio padrão, ele avisa em 37% das listas, e com 1.000 arredondados em passos de um décimo,
  em todas. A solução é somar a cada valor um número aleatório entre menos meio passo e meio passo: assim, ele avisou
  em menos de 1% delas.
- **Um grupo apertado na borda de outro largo e plano é um só pico, mas ele avisa demais**, por exemplo com tempos
  que têm um mínimo onde caem muitos deles. Com 10% de 300 valores no grupo e os outros uniformes, 26% das listas têm
  um `p_value` menor que 0,05, 12% menor que 0,01 e 4% menor que 0,001. O teste é assim, e o pacote de Python faz o
  mesmo.
- Os valores precisam ser independentes. Se cada um se parece com o anterior, por exemplo porque a máquina ficou mais
  lenta por um tempo, ele avisa demais.
- Com menos de quatro valores, ele não tem como saber, e `p_value` é 1. O mínimo que ele dá é 0,0001.
- Para comparar os dados com uma forma que você conhece, como a normal, use o
  [goodfit](https://crates.io/crates/goodfit).

## Como é testado

- Contra a definição: 600 listas resolvidas com a programação linear do scipy, com grupos e valores repetidos. Fora
  deste repositório, mais 9.000, e todas deram o mesmo.
- Contra o pacote de Python, executado em 10.200 listas: o mesmo, exceto nas de menos de quatro valores, ou com todos
  iguais ou à mesma distância, em que o pacote dá 0.
- A probabilidade, com novos dados uniformes: de 200.000 listas de cada tamanho, de 4 a 35 valores, entre 4,7% e 5,1%
  ficaram abaixo de 0,05. Com forma normal ou exponencial, menos de 1%.
- Com números muito grandes, muito pequenos e quase iguais, e com quaisquer bits.

## Método

J. A. Hartigan e P. M. Hartigan, [The Dip Test of Unimodality](https://doi.org/10.1214/aos/1176346577), Annals of
Statistics 13 (1985). A probabilidade vem de uma tabela de simulações com dados uniformes, que
[table.rs](../examples/table.rs) refaz: 2.000.000 de listas de cada tamanho até 500, 1.000.000 de cada um até 5.000,
e 200.000 de 40.000. Para mais valores, ele usa a última.

## Versão mínima de Rust suportada

Rust 1.88. Ele não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/diptest/discussions) para perguntas.

## Licença

O [diptest](https://github.com/fernandodilland/diptest) é distribuído sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
