# diptest

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![crates.io downloads](https://img.shields.io/crates/d/diptest?style=social&logo=rust)](https://crates.io/crates/diptest)
[![docs.rs](https://img.shields.io/docsrs/diptest?style=social&logo=docsdotrs)](https://docs.rs/diptest)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/diptest/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/diptest/actions/workflows/ci.yml)

Hartigan のディップ検定（dip test）です。これらの数値の分布には、山が一つだけあるのでしょうか、それとも二つ以上あるのでしょうか。

キャッシュがある場合とない場合の時間や、二種類のプロセッサコアでの時間には、山が二つあります。平均はその間の、ほとんど何もないところに来ますが、それを警告するものはありません。この検定は、形を何も仮定せずに警告します。

検定の定義から書き起こした、独自の実装です。[R](https://github.com/mmaechler/diptest) と [Python](https://github.com/RUrlus/diptest) にある同じ名前のパッケージとは関係ありません。

## 使い方

```sh
cargo add diptest
```

```rust
let test = diptest::diptest(&times)?;
if test.p_value < 0.05 {
    println!("more than one peak; the main one is {:?}", test.peak);
}
```

`dip` は、データが「山が一つ」の状態からどれだけ離れているかを、0 から 0.25 までで表します。`p_value` は、山が一つしかない一様分布のデータが、偶然このように見える頻度です。`peak` は、主な山の位置です。

次は、200 回のリクエストの時間です。四回に一回は、キャッシュにありませんでした（[latency.rs](../examples/latency.rs)）。

```text
average: 1.20 ms, and 18 of 200 are closer than 0.05 ms to it
dip = 0.0421, p = 0.0117, n = 200
more than one peak; the main one: 0.92 to 1.05 ms
```

依存クレートはありません。1,000 個の数値なら 0.05 ms、1,000,000 個なら 0.1 秒で終わります。

## 使う前に

- 山の数は数えません。データをどこで分ければよいかも示しません。
- 近くにある二つの山や、とても小さな山は、一つに見えます。何も見つからなくても、山が一つだけだという証明にはなりません。時間の 35% が 8% 遅く、ノイズが 1.2% のとき、警告するのは 30 個のリストの 64%、100 個のリストの 99% です。
- **丸めたデータは、山がたくさんあるように見えます。** 値ごとに山が一つずつできるからです。正規分布の形をした 100 個の値を、標準偏差の五分の一の刻みに丸めると、37% のリストで警告します。1,000 個の値を十分の一の刻みに丸めると、すべてのリストで警告します。対処するには、それぞれの値に、マイナス半刻みからプラス半刻みまでの乱数を足します。そうすると、警告は 1% 未満になりました。
- **広くて平らなグループの端に狭いグループがあっても、山は一つですが、警告が多くなりすぎます。** たとえば、下限があり、多くの値がそこに集まる時間のデータです。300 個の値の 10% が狭いグループにあり、残りが一様に分布しているとき、`p_value` は 26% のリストで 0.05 未満、12% で 0.01 未満、4% で 0.001 未満になります。これは検定そのものの性質で、Python のパッケージでも同じです。
- 値は互いに独立でなければなりません。たとえばマシンがしばらく遅くなっていたために、それぞれの値が一つ前の値と似ていると、警告が多くなりすぎます。
- 値が四つ未満のときは判断できず、`p_value` は 1 になります。返す値の最小は 0.0001 です。
- 正規分布のような、すでに分かっている形とデータを比べるには、[goodfit](https://crates.io/crates/goodfit) を使ってください。

## テスト方法

- 定義と比べます。scipy の線形計画法で解いた 600 件のリストで、グループに分かれたものや、値が重複するものを含みます。このリポジトリの外でも、さらに 9,000 件で比べ、すべて同じでした。
- Python のパッケージと比べます。10,200 件のリストで実行し、同じ結果でした。例外は、値が四つ未満のリストと、すべての値が等しいか等間隔に並ぶリストで、そこではパッケージが 0 を返します。
- 確率を、新しい一様分布のデータで確認します。4 個から 35 個までの各サイズの 200,000 件のリストのうち、0.05 を下回ったのは 4.7% から 5.1% でした。正規分布や指数分布の形では、1% 未満です。
- とても大きい数、とても小さい数、ほとんど等しい数、さらに任意のビットの並びでも試します。

## 手法

J. A. Hartigan と P. M. Hartigan の [The Dip Test of Unimodality](https://doi.org/10.1214/aos/1176346577)、Annals of Statistics 13（1985）によるものです。確率は、一様分布のデータによるシミュレーションの表から求めます。この表は [table.rs](../examples/table.rs) で作り直せます。リストの数は、500 個までの各サイズで 2,000,000 件、5,000 個までの各サイズで 1,000,000 件、40,000 個で 200,000 件です。それより値が多いときは、最後のものを使います。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/diptest/discussions) をご利用ください。

## ライセンス

[diptest](https://github.com/fernandodilland/diptest) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
