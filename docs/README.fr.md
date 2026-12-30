# diptest

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![crates.io downloads](https://img.shields.io/crates/d/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![docs.rs](https://img.shields.io/docsrs/diptest?style=social&logo=docsdotrs)](https://docs.rs/diptest)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/diptest/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/diptest/actions/workflows/ci.yml)

Le dip test de Hartigan : ces nombres ont-ils un seul pic, ou plusieurs ?

Les temps avec et sans cache, ou issus de deux types de cœurs de processeur, ont deux pics. La moyenne tombe entre
les deux, là où il n'y a presque rien, et rien n'avertit. Ce crate, lui, avertit, sans supposer aucune forme.

C'est une implémentation indépendante, écrite à partir de la définition du test. Elle n'a aucun lien avec les paquets
du même nom pour [R](https://github.com/mmaechler/diptest) et [Python](https://github.com/RUrlus/diptest).

## Utilisation

```sh
cargo add diptest
```

```rust
let test = diptest::diptest(&times)?;
if test.p_value < 0.05 {
    println!("more than one peak; the main one is {:?}", test.peak);
}
```

`dip` dit à quel point les données sont loin d'avoir un seul pic, de 0 à 0,25. `p_value` dit à quelle fréquence des
données uniformes, qui n'ont qu'un seul pic, auraient cet aspect par hasard. `peak` dit où se trouve le pic
principal.

Voici les temps de 200 requêtes, dont une sur quatre n'était pas dans le cache
([latency.rs](../examples/latency.rs)) :

```text
average: 1.20 ms, and 18 of 200 are closer than 0.05 ms to it
dip = 0.0421, p = 0.0117, n = 200
more than one peak; the main one: 0.92 to 1.05 ms
```

Il n'a aucune dépendance. 1 000 nombres prennent 0,05 ms, et 1 000 000 prennent 0,1 s.

## Avant de l'utiliser

- Il ne compte pas les pics et ne dit pas où séparer les données.
- Deux pics proches, ou un très petit, ressemblent à un seul. S'il ne trouve rien, cela ne prouve pas qu'il n'y en a
  qu'un. Quand 35 % des temps sont 8 % plus lents, avec un bruit de 1,2 %, il avertit dans 64 % des échantillons de
  30 temps, et dans 99 % de ceux de 100.
- **Les données arrondies semblent avoir beaucoup de pics**, un pour chaque valeur. Avec 100 valeurs de forme
  normale, arrondies par pas d'un cinquième de leur écart type, il avertit dans 37 % des échantillons, et avec 1 000
  arrondies par pas d'un dixième, dans tous. La solution est d'ajouter à chaque valeur un nombre aléatoire entre
  moins un demi-pas et un demi-pas : il n'avertissait alors que dans moins de 1 % des échantillons.
- **Un groupe serré au bord d'un autre, large et plat, forme un seul pic, mais il avertit trop souvent**, par exemple
  avec des temps qui ont un minimum sur lequel beaucoup d'entre eux tombent. Avec 10 % de 300 valeurs dans le groupe
  et les autres uniformes, 26 % des échantillons ont un `p_value` inférieur à 0,05, 12 % inférieur à 0,01 et 4 %
  inférieur à 0,001. Le test est ainsi fait, et le paquet Python fait la même chose.
- Les valeurs doivent être indépendantes. Si chacune ressemble à la précédente, par exemple parce que la machine a
  été plus lente pendant un moment, il avertit trop souvent.
- Avec moins de quatre valeurs, il ne peut pas se prononcer, et `p_value` vaut 1. Le minimum qu'il donne est 0,0001.
- Pour comparer les données à une forme que vous connaissez, comme la loi normale, utilisez
  [goodfit](https://crates.io/crates/goodfit).

## Comment il est testé

- Par rapport à la définition : 600 échantillons résolus avec la programmation linéaire de scipy, avec des groupes et
  des valeurs répétées. En dehors de ce dépôt, 9 000 de plus, et tous ont donné le même résultat.
- Par rapport au paquet Python, exécuté sur 10 200 échantillons : le même résultat, sauf pour ceux de moins de quatre
  valeurs, ou dont toutes les valeurs sont égales ou à la même distance, où le paquet donne 0.
- La probabilité, avec de nouvelles données uniformes : sur 200 000 échantillons de chaque taille, de 4 à 35 valeurs,
  entre 4,7 % et 5,1 % étaient en dessous de 0,05. Avec une forme normale ou exponentielle, moins de 1 %.
- Avec des nombres très grands, très petits et presque égaux, et avec n'importe quels bits.

## Méthode

J. A. Hartigan et P. M. Hartigan, [The Dip Test of Unimodality](https://doi.org/10.1214/aos/1176346577), Annals of
Statistics 13 (1985). La probabilité vient d'une table de simulations avec des données uniformes, que
[table.rs](../examples/table.rs) recalcule : 2 000 000 d'échantillons de chaque taille jusqu'à 500, 1 000 000 de
chacune jusqu'à 5 000, et 200 000 de taille 40 000. Pour plus de valeurs, il utilise la dernière.

## Version minimale de Rust prise en charge

Rust 1.88. Il n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus. Lisez d'abord
[CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/diptest/discussions) pour vos questions.

## Licence

[diptest](https://github.com/fernandodilland/diptest) est distribué sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
