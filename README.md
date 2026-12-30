# diptest

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![crates.io downloads](https://img.shields.io/crates/d/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![docs.rs](https://img.shields.io/docsrs/diptest?style=social&logo=docsdotrs)](https://docs.rs/diptest)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/diptest/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/diptest/actions/workflows/ci.yml)

Hartigan's dip test: do these numbers have one peak, or more?

Times with and without cache, or from two kinds of processor cores, have two peaks. The average falls between them,
where there is almost nothing, and nothing warns about it. This does, without assuming any shape.

It is an independent implementation, written from the definition of the test. It is not related to the packages with
the same name for [R](https://github.com/mmaechler/diptest) and [Python](https://github.com/RUrlus/diptest).

## Usage

```sh
cargo add diptest
```

```rust
let test = diptest::diptest(&times)?;
if test.p_value < 0.05 {
    println!("more than one peak; the main one is {:?}", test.peak);
}
```

`dip` is how far the data is from having one peak, from 0 to 0.25. `p_value` is how often uniform data,
which has only one peak, would look like this by chance. `peak` is where the main peak is.

These are the times of 200 requests, where one in four was not in the cache
([latency.rs](examples/latency.rs)):

```text
average: 1.20 ms, and 18 of 200 are closer than 0.05 ms to it
dip = 0.0421, p = 0.0117, n = 200
more than one peak; the main one: 0.92 to 1.05 ms
```

It has no dependencies. 1,000 numbers take 0.05 ms, and 1,000,000 take 0.1 s.

## Before you use it

- It does not count the peaks, and does not say where to split the data.
- Two peaks that are close, or a very small one, look like one. If it finds nothing, that does not prove that there is
  only one. When 35 % of the times are 8 % slower, with a noise of 1.2 %, it warns in 64 % of the lists of 30
  times, and in 99 % of those of 100.
- **Rounded data looks like many peaks**, one in each value. With 100 values of a normal shape, rounded to a fifth
  of their standard deviation, it warns in 37 % of the lists, and with 1,000 rounded to a tenth, in all. The solution
  is to add to each value a number at random between minus half a step and half a step: then it was less than 1 %.
- **A narrow group at the edge of a wide and flat one is a single peak, but it warns too often**, for example with
  times that have a minimum where many of them are. With 10 % of 300 values in the group and the others uniform, 26 %
  of the lists have a `p_value` of less than 0.05, 12 % of less than 0.01, and 4 % of less than 0.001. The test is
  like this, and the Python package does the same.
- The values must be independent. If each one is like the one before, for example because the machine was slower for a
  while, it warns too often.
- With fewer than four values it cannot tell, and `p_value` is 1. The least that it gives is 0.0001.
- To compare the data with a shape that you know, like a normal one, use
  [goodfit](https://crates.io/crates/goodfit).

## How it is tested

- Against the definition: 600 lists solved with the linear programming of scipy, with groups and repeated values.
  Outside of this repository, 9,000 more, and all were the same.
- Against the Python package, run on 10,200 lists: the same, except for those of fewer than four values, or with all of
  them equal or at the same distance, where the package gives 0.
- The probability, with new uniform data: of 200,000 lists of each size, from 4 to 35 values, between 4.7 % and 5.1 %
  were under 0.05. With a normal or an exponential shape, less than 1 %.
- With very large, very small and almost equal numbers, and with any bits at all.

## Method

J. A. Hartigan and P. M. Hartigan, [The Dip Test of Unimodality](https://doi.org/10.1214/aos/1176346577), Annals of
Statistics 13 (1985). The probability is from a table of simulations with uniform data, which
[table.rs](examples/table.rs) makes again: 2,000,000 lists of each size up to 500, 1,000,000 of each one up to
5,000, and 200,000 of 40,000. For more values it uses the last one.

## Minimum supported Rust version

Rust 1.88. It has no dependencies.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/diptest/discussions) for questions.

## License

[diptest](https://github.com/fernandodilland/diptest) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
