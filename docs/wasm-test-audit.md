# WASM と共通 YAML のテスト範囲

調査基準は `a846741`。画面から使う SDK の経路と、共通 YAML から生成されたテストが実行する経路を照合した。

## 再確認する方法

リポジトリのルートから実行する。生成物を作り直す場合は先に [新クレート追加手順](adding-a-crate-e2e.md) に従う。

```sh
(cd rust-crate && cargo test -p integration-tests)
(cd web-app && npm run audit:wasm)
```

- Rust は動的ランナーで YAML を実行する。監査コマンドはランナーの分岐の有無を調べるため、Rust の実行結果は上記の cargo コマンドで別途確認する。
- 監査コマンドは生成済みの Vitest だけを実行し、クレート名と関数名ごとに YAML の件数と成功したケース数を比較する。引数と期待値の内容の一致までは比較しない。
- `npm run audit:wasm -- --strict` では、件数の不一致やランナーの分岐漏れがあると終了コードが 1 になる。未呼び出しの手書き関数は一覧表示のみ。現時点では多項式の2件により終了コードが 1 になる。
- `wasm/src/lib.rs` から直接登録される手書きモジュールの公開関数を対象に、Vite のテスト実行中だけ wasm-bindgen の JS に呼び出し記録を追加する。生成ファイルは書き換えない。現在の `pub mod`、`#[wasm_bindgen]` または `js_name` 付きの公開自由関数の記法に対応する。クラスメソッド、生成された include ファイル、未登録の `statistics_manual.rs` は手書き関数の集計に含めない。
- 呼び出し数には入力の解析・出力の整形も含む。関数が呼ばれたことだけでは、戻り値や画面操作の正しさは保証できない。

## 調査結果

実クレート11件の共通 YAML は145ケース。Rust は145件、生成された TypeScript は143件が成功した。別の6件を含む `test-cases.yml` は仕様例であり、両側の対象外。通常の Vitest 合計158件には生成テスト以外の15件も含まれる。

| 手書きモジュール | 公開関数数 | 生成テストで呼ばれた数 | 主な用途 |
| --- | ---: | ---: | --- |
| algebraic_dto | 46 | 32 | 有理数、記号式、複素数 |
| concrete_math_manual | 14 | 0 | 総和、漸化式、有限差分 |
| solver_manual | 15 | 0 | 多項式の求根と四則演算 |
| special_functions | 5 | 0 | 特殊関数の独立したエクスポート |
| 合計 | 80 | 32 | |

### 要修正の計算結果

`/concrete-math/recurrence` の入力は右辺の係数であり、数値計算と記号計算に同じ符号の係数を渡している。数値計算は右辺、記号計算の Rust 関数は左辺に移した係数を受け取る。手書きの `solve_recurrence_symbolic` がその変換をしていない。

1. 係数を `[2]`、初期値を `[1]` とする。期待する漸化式は aₙ = 2aₙ₋₁。
2. SDK の `solveRecurrence` と `evalClosedForm`、および `evalRecurrenceIterative` は n = 3 でともに 8 を返す。
3. `solveRecurrenceSymbolic` の戻り値に `symbolicExprSubstituteDto` で n = 3 を代入し簡約すると −8 になる。係数を記号計算側だけ −2 にすると 8 になる。偶数の n だけでは見落とす。
4. 初期設定の係数 `[1,1]`、初期値 `[0,1]` でも数値計算はフィボナッチ数列だが、記号計算の特性方程式は x² + x + 1 になる。

修正時は記号計算の入口で符号を統一し、斉次・非斉次の両方で奇数項と偶数項を照合する。Rust 側の左辺形式を使っている他の呼び出し元は維持する。

### テストの生成漏れと経路の違い

- `polynomial.yml` の `PolynomialSolver::solve_rational` 2件だけが Rust 専用になっている。`tools/inspector/src/ts_test_gen.rs` は通常の API 経路で型名が `Api` で終わらなければ生成をスキップする。画面の `PolynomialSolverHelper.solveRationalCsv` は手書きの `solve_polynomial_rational` を呼ぶ。SDK から係数 `6,-5,1` で解 2, 3 を確認した。
- 総和の YAML は整数用の `ConcreteMathApi::arithmetic_geometric_sum` を通る。画面の `arith_geom_sum` では記号式の DTO を使う。両者で初項2、公差3、公比1、上限3の結果26を確認した。
- 特殊関数の画面は `WasmConcreteMathApi.sf_*` を呼ぶ。手書きの同名の自由関数は別経路。5関数で代表入力を比較したところ一致した。
- 未呼び出し48関数には別途、一時的な SDK・WASM の呼び出し確認を行った。実行時例外はなかったが、上記の漸化式のように数値照合で初めて分かる不一致がある。この確認は生成テストの件数には含めない。

次は漸化式の符号を修正し、画面と YAML が同じ公開 API を通るように多項式と離散数学の入口を整理する。クレート別のテスト生成ルールを増やさず、生成できなかった関数は Inspector が理由を表示する方針が望ましい。
