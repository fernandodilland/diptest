# diptest

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![crates.io downloads](https://img.shields.io/crates/d/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![docs.rs](https://img.shields.io/docsrs/diptest?style=social&logo=docsdotrs)](https://docs.rs/diptest)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/diptest/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/diptest/actions/workflows/ci.yml)

La prueba del dip de Hartigan: ¿estos números tienen un solo pico, o más?

Los tiempos con y sin caché, o de dos tipos de núcleo del procesador, tienen dos picos. El promedio cae en medio, donde
casi no hay nada, y nada avisa. Esta prueba avisa, sin suponer ninguna forma.

Es una implementación independiente, escrita desde la definición de la prueba. No tiene relación con los paquetes del
mismo nombre para [R](https://github.com/mmaechler/diptest) y [Python](https://github.com/RUrlus/diptest).

## Cómo se usa

```sh
cargo add diptest
```

```rust
let test = diptest::diptest(&times)?;
if test.p_value < 0.05 {
    println!("more than one peak; the main one is {:?}", test.peak);
}
```

`dip` es qué tan lejos están los datos de tener un solo pico, de 0 a 0.25. `p_value` es cada cuánto se verían así por
casualidad unos datos uniformes, que tienen un solo pico. `peak` es dónde está el pico principal.

Estos son los tiempos de 200 peticiones, donde una de cada cuatro no estaba en la caché
([latency.rs](../examples/latency.rs)):

```text
average: 1.20 ms, and 18 of 200 are closer than 0.05 ms to it
dip = 0.0421, p = 0.0117, n = 200
more than one peak; the main one: 0.92 to 1.05 ms
```

No tiene dependencias. 1,000 números tardan 0.05 ms, y 1,000,000 tardan 0.1 s.

## Antes de usarla

- No cuenta los picos ni dice dónde separar los datos.
- Dos picos cercanos, o uno muy chico, parecen uno solo. Si no encuentra nada, eso no prueba que haya solo uno.
  Cuando 35 % de los tiempos son 8 % más lentos, con un ruido de 1.2 %, avisa en 64 % de las listas de 30 tiempos, y
  en 99 % de las de 100.
- **Los datos redondeados parecen tener muchos picos**, uno en cada valor. Con 100 datos de forma
  normal, redondeados a un quinto de su desviación estándar, avisa en 37 % de las listas, y con 1,000 redondeados a un
  décimo, en todas. La solución es sumar a cada dato un número al azar entre menos medio paso y medio paso: así fue
  menos de 1 %.
- **Un grupo apretado en la orilla de otro ancho y plano es un solo pico, pero avisa de más**, por ejemplo con tiempos
  que tienen un mínimo donde caen muchos. Con 10 % de 300 valores en el grupo y los demás uniformes, 26 % de las listas
  tienen un `p_value` menor que 0.05, 12 % menor que 0.01 y 4 % menor que 0.001. La prueba es así, y el paquete de
  Python hace lo mismo.
- Los valores deben ser independientes. Si cada uno se parece al anterior, por ejemplo porque la máquina estuvo lenta un
  rato, avisa de más.
- Con menos de cuatro valores no puede saberlo, y `p_value` es 1. Lo mínimo que da es 0.0001.
- Para comparar los datos con una forma que ya conoces, como la normal, usa
  [goodfit](https://crates.io/crates/goodfit).

## Cómo se prueba

- Contra la definición: 600 listas resueltas con la programación lineal de scipy, con grupos y valores repetidos. Fuera
  de este repositorio, otras 9,000, y todas dieron lo mismo.
- Contra el paquete de Python, corrido con 10,200 listas: lo mismo, salvo en las de menos de cuatro valores, o con todos
  iguales o a la misma distancia, donde el paquete da 0.
- La probabilidad, con datos uniformes nuevos: de 200,000 listas de cada tamaño, de 4 a 35 datos, entre 4.7 % y 5.1 %
  quedaron por debajo de 0.05. Con forma normal o exponencial, menos de 1 %.
- Con números muy grandes, muy chicos y casi iguales, y con cualquier combinación de bits.

## Método

J. A. Hartigan y P. M. Hartigan, [The Dip Test of Unimodality](https://doi.org/10.1214/aos/1176346577), Annals of
Statistics 13 (1985). La probabilidad sale de una tabla de simulaciones con datos uniformes, que
[table.rs](../examples/table.rs) vuelve a hacer: 2,000,000 de listas de cada tamaño hasta 500, 1,000,000 de cada uno
hasta 5,000, y 200,000 de 40,000. Para más valores usa la última.

## Versión mínima de Rust

Rust 1.88. No tiene dependencias.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/diptest/discussions) para las preguntas.

## Licencia

[diptest](https://github.com/fernandodilland/diptest) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
