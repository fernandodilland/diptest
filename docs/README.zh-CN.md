# diptest

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![crates.io downloads](https://img.shields.io/crates/d/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![docs.rs](https://img.shields.io/docsrs/diptest?style=social&logo=docsdotrs)](https://docs.rs/diptest)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/diptest/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/diptest/actions/workflows/ci.yml)

Hartigan 的 dip 检验：这些数字只有一个峰，还是有多个峰？

有缓存和没有缓存时的耗时，或者来自两种处理器核心的耗时，都有两个峰。平均值落在两个峰之间，那里几乎什么都没有，而且没有任何提示。这个检验会给出提示，而且不预设任何形状。

它是根据检验的定义编写的独立实现，与 [R](https://github.com/mmaechler/diptest) 和 [Python](https://github.com/RUrlus/diptest) 的同名包没有关系。

## 用法

```sh
cargo add diptest
```

```rust
let test = diptest::diptest(&times)?;
if test.p_value < 0.05 {
    println!("more than one peak; the main one is {:?}", test.peak);
}
```

`dip` 表示数据离“只有一个峰”有多远，从 0 到 0.25。`p_value` 表示只有一个峰的均匀分布数据纯属巧合地呈现这种样子的频率。`peak` 是主峰所在的位置。

下面是 200 个请求的耗时，其中每四个就有一个不在缓存中（[latency.rs](../examples/latency.rs)）：

```text
average: 1.20 ms, and 18 of 200 are closer than 0.05 ms to it
dip = 0.0421, p = 0.0117, n = 200
more than one peak; the main one: 0.92 to 1.05 ms
```

它没有依赖项。1,000 个数字需要 0.05 ms，1,000,000 个需要 0.1 s。

## 使用之前

- 它不数有几个峰，也不说明该在哪里把数据分开。
- 两个离得很近的峰，或者一个很小的峰，看起来就像只有一个。如果它什么都没发现，并不能证明只有一个峰。当 35% 的耗时慢了 8%，噪声为 1.2% 时，在每组 30 个耗时的数据中，它对 64% 发出警告；在每组 100 个的数据中，是 99%。
- **经过四舍五入的数据看起来像有很多峰**，每个值上都有一个。对于 100 个服从正态分布的值，如果舍入到标准差的五分之一，它会对 37% 的数据组发出警告；如果是 1,000 个值，舍入到十分之一，则对所有数据组都发出警告。解决办法是给每个值加上一个随机数，范围从负半个步长到正半个步长：这样之后，比例不到 1%。
- **在一组又宽又平的数据边缘有一组很集中的数据，这仍是单峰，但它会警告得过多**，例如耗时有一个最小值，而许多耗时都落在那里。如果 300 个值中有 10% 在集中的那组，其余的均匀分布，那么 26% 的数据组的 `p_value` 小于 0.05，12% 小于 0.01，4% 小于 0.001。这个检验就是这样，Python 包也一样。
- 各个值必须是独立的。如果每个值都和前一个相近，例如因为机器有一段时间变慢了，它会警告得过多。
- 少于四个值时，它无法判断，`p_value` 为 1。它给出的最小值是 0.0001。
- 要把数据与你已知的形状（例如正态分布）做比较，请使用 [goodfit](https://crates.io/crates/goodfit)。

## 它是如何测试的

- 与定义对比：600 组数据，用 scipy 的线性规划求解，其中包括分成几组的数据和重复的值。在本仓库之外又做了 9,000 组，结果全部相同。
- 与 Python 包对比，用它运行了 10,200 组数据：结果相同，只有少于四个值、所有值都相等或间距都相同的情况除外，这时那个包给出 0。
- 概率，使用新的均匀分布数据：每种大小（4 到 35 个值）各 200,000 组，其中有 4.7% 到 5.1% 低于 0.05。对于正态分布或指数分布，不到 1%。
- 使用非常大、非常小和几乎相等的数字，以及任意的比特组合。

## 方法

J. A. Hartigan 和 P. M. Hartigan，[The Dip Test of Unimodality](https://doi.org/10.1214/aos/1176346577)，Annals of Statistics 13（1985）。概率来自一张用均匀分布数据模拟得到的表，[table.rs](../examples/table.rs) 可以重新生成它：500 以内的每种大小各 2,000,000 组，5,000 以内的每种大小各 1,000,000 组，大小为 40,000 的有 200,000 组。如果值更多，就使用最后一项。

## 最低支持的 Rust 版本

Rust 1.88。它没有依赖项。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/diptest/discussions) 提问。

## 许可证

[diptest](https://github.com/fernandodilland/diptest) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
