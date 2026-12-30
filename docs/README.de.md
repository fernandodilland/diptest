# diptest

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![crates.io downloads](https://img.shields.io/crates/d/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![docs.rs](https://img.shields.io/docsrs/diptest?style=social&logo=docsdotrs)](https://docs.rs/diptest)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/diptest/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/diptest/actions/workflows/ci.yml)

Hartigans Dip-Test: Haben diese Zahlen nur einen Gipfel oder mehrere?

Zeiten mit und ohne Cache oder von zwei Arten von Prozessorkernen haben zwei Gipfel. Der Durchschnitt liegt
dazwischen, wo fast nichts ist, und nichts warnt davor. Dieser Test warnt, ohne irgendeine Form vorauszusetzen.

Es ist eine unabhängige Implementierung, geschrieben nach der Definition des Tests. Sie steht in keiner Verbindung
zu den gleichnamigen Paketen für [R](https://github.com/mmaechler/diptest) und
[Python](https://github.com/RUrlus/diptest).

## Verwendung

```sh
cargo add diptest
```

```rust
let test = diptest::diptest(&times)?;
if test.p_value < 0.05 {
    println!("more than one peak; the main one is {:?}", test.peak);
}
```

`dip` sagt, wie weit die Daten davon entfernt sind, nur einen Gipfel zu haben, von 0 bis 0,25. `p_value` sagt, wie
oft gleichverteilte Daten, die nur einen Gipfel haben, rein zufällig so aussehen würden. `peak` sagt, wo der
Hauptgipfel liegt.

Das sind die Zeiten von 200 Anfragen, von denen jede vierte nicht im Cache war
([latency.rs](../examples/latency.rs)):

```text
average: 1.20 ms, and 18 of 200 are closer than 0.05 ms to it
dip = 0.0421, p = 0.0117, n = 200
more than one peak; the main one: 0.92 to 1.05 ms
```

Es hat keine Abhängigkeiten. 1.000 Zahlen dauern 0,05 ms, 1.000.000 dauern 0,1 s.

## Bevor du es verwendest

- Es zählt die Gipfel nicht und sagt nicht, wo man die Daten trennen sollte.
- Zwei Gipfel, die nah beieinanderliegen, oder ein sehr kleiner sehen wie ein einziger aus. Findet es nichts,
  beweist das nicht, dass es nur einen gibt. Sind 35 % der Zeiten um 8 % langsamer, bei einem Rauschen von 1,2 %,
  warnt es bei 64 % der Listen mit 30 Zeiten und bei 99 % der Listen mit 100.
- **Gerundete Daten sehen nach vielen Gipfeln aus**, einem bei jedem Wert. Bei 100 normalverteilten Werten,
  gerundet auf ein Fünftel ihrer Standardabweichung, warnt es bei 37 % der Listen, und bei 1.000 Werten, gerundet
  auf ein Zehntel, bei allen. Die Lösung ist, zu jedem Wert eine Zufallszahl zwischen minus einem halben und plus
  einem halben Rundungsschritt zu addieren: Damit waren es weniger als 1 %.
- **Eine schmale Gruppe am Rand einer breiten und flachen ist ein einziger Gipfel, aber der Test warnt zu oft**,
  zum Beispiel bei Zeiten mit einem Minimum, auf dem viele von ihnen liegen. Gehören 10 % von 300 Werten zu der
  Gruppe und sind die übrigen gleichverteilt, haben 26 % der Listen einen `p_value` unter 0,05, 12 % einen unter
  0,01 und 4 % einen unter 0,001. So ist der Test, und das Python-Paket macht dasselbe.
- Die Werte müssen unabhängig sein. Ähnelt jeder dem vorherigen, etwa weil die Maschine eine Weile langsamer war,
  warnt es zu oft.
- Bei weniger als vier Werten kann es nichts sagen, und `p_value` ist 1. Der kleinste Wert, den es ausgibt, ist
  0,0001.
- Um die Daten mit einer Form zu vergleichen, die du kennst, etwa mit der Normalverteilung, nimm
  [goodfit](https://crates.io/crates/goodfit).

## Wie es getestet wird

- Gegen die Definition: 600 Listen, gelöst mit der linearen Programmierung von scipy, mit Gruppen und wiederholten
  Werten. Außerhalb dieses Repositorys weitere 9.000, und alle ergaben dasselbe.
- Gegen das Python-Paket, ausgeführt mit 10.200 Listen: dasselbe, außer bei weniger als vier Werten oder wenn alle
  Werte gleich sind oder denselben Abstand haben. Dort gibt das Paket 0 aus.
- Die Wahrscheinlichkeit, mit neuen gleichverteilten Daten: Von 200.000 Listen jeder Größe, von 4 bis 35 Werten,
  lagen zwischen 4,7 % und 5,1 % unter 0,05. Bei einer Normal- oder Exponentialverteilung waren es weniger als
  1 %.
- Mit sehr großen, sehr kleinen und fast gleichen Zahlen und mit völlig beliebigen Bits.

## Methode

J. A. Hartigan und P. M. Hartigan, [The Dip Test of Unimodality](https://doi.org/10.1214/aos/1176346577), Annals
of Statistics 13 (1985). Die Wahrscheinlichkeit stammt aus einer Tabelle von Simulationen mit gleichverteilten
Daten, die [table.rs](../examples/table.rs) neu berechnet: 2.000.000 Listen jeder Größe bis 500, 1.000.000 jeder
Größe bis 5.000 und 200.000 mit 40.000 Werten. Bei noch mehr Werten benutzt es die letzte.

## Minimal unterstützte Rust-Version

Rust 1.88. Es hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst [CONTRIBUTING.md](../CONTRIBUTING.md) und
nutze die [Discussions](https://github.com/fernandodilland/diptest/discussions) für Fragen.

## Lizenz

[diptest](https://github.com/fernandodilland/diptest) wird unter der [MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
