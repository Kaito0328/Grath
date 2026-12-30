# 行列分解の DTO と画面の利用方法

行列分解画面は生成された `NumericMatrix` と `ExactMatrix` を使う。
配列の外側が行、内側が列。空の行列と列数の揃わない入力はエラーになる。

| 演算 | 数値 | 厳密 | 結果のフィールド |
| --- | --- | --- | --- |
| LU | `lu()` | `luRational()`、`luSymbolic()` | `lower`、`upper` |
| QR | `qr()` | `qrSymbolic()` | `q`、`r` |
| SVD | `svd()` | `svdSymbolic()` | `u`、`s`、`v` |
| 固有値 | `eigen()` | `eigenvaluesRational()` | `values`、数値の場合は `vectors` も返す |

アプリの SDK 初期化後に同期的に呼び出せる。

```ts
import { NumericMatrix, ExactMatrix } from "@my-project/client-sdk";

const { q, r } = NumericMatrix.fromDto({ values: [[2, 1], [0, 3]] }).qr();
const { lower } = ExactMatrix.fromDto({ values: [["3", "0"], ["1", "2"]] }).luRational();
// lower[1][0] は文字列 "1/3"
```

- 数値は有限の number を入力する。LU は従来どおりピボットなし。SVD の v は転置前の行列で、数値では U S Vᵀ、記号では U S Vᴴ で復元する。
- 固有ベクトルは列ごとに並ぶ。values[j] に対応する列の i 番目の要素は vectors[i][j]。
- 厳密計算ではセルごとの文字列を Rust で解釈する。非整数の有理数は分数で渡す。Rust 側の数値範囲と記号計算の制約は引き続き適用される。
- 有理数 QR・有理数 SVD・記号入力の固有値は未実装。従来の画面と同様に、厳密固有値と SVD のサイズ上限を超える有理数入力では警告付きで数値計算に切り替える。

## 変更の手順

1. `rust-crate/crates/linalg/src/decomposition/` で公開する型と演算を定義する。既存の文字列 API は `api.rs` に残す。
2. `integration-tests/test_cases/linalg.yml` に JSON 形式の入力と期待値を加え、rust-crate で `cargo run --locked -p inspector -- dev -n linalg` を実行する。
3. [検証手順](testing.md) に従い、生成された両言語のテストと、行列の復元、保存用の値、表示の切り替えを確認する。

フロントエンドでは `features/linalg/services/decomposition.ts` が結果を表示・保存用に変換する。
コピー・変数保存と旧 API を使う検算には既存の CSV 形式を維持する。加算・乗算・逆行列の旧形式は `model/solverResults.ts` に分離している。
