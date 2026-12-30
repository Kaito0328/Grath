# WASM と共通 YAML のテスト範囲

Phase 6 の修正後に、画面から使う SDK の経路と、共通 YAML から生成されたテストが実行する経路を照合した。

## 再確認する方法

リポジトリのルートから実行する。生成物を作り直す場合は先に [新クレート追加手順](adding-a-crate-e2e.md) に従う。

```sh
(cd rust-crate && cargo test -p integration-tests)
(cd web-app && npm run audit:wasm)
```

- Rust は動的ランナーで YAML を実行する。監査コマンドはランナーの分岐の有無を調べるため、Rust の実行結果は上記の cargo コマンドで別途確認する。
- 監査コマンドは生成済みの Vitest だけを実行し、クレート名と関数名ごとに YAML の件数と成功したケース数を比較する。引数と期待値の内容の一致までは比較しない。
- `npm run audit:wasm -- --strict` では、件数の不一致やランナーの分岐漏れがあると終了コードが 1 になる。未呼び出しの手書き関数は一覧表示のみ。
- `wasm/src/lib.rs` から直接登録される手書きモジュールの公開関数を対象に、Vite のテスト実行中だけ wasm-bindgen の JS に呼び出し記録を追加する。生成ファイルは書き換えない。現在の `pub mod`、`#[wasm_bindgen]` または `js_name` 付きの公開自由関数の記法に対応する。クラスメソッド、生成された include ファイル、未登録の `statistics_manual.rs` は手書き関数の集計に含めない。
- 呼び出し数には入力の解析・出力の整形も含む。関数が呼ばれたことだけでは、戻り値や画面操作の正しさは保証できない。

## 調査時点の結果

以下は Phase 6 の記録です。最新のテスト総数は `npm test`、生成ケースの照合は `npm run audit:wasm -- --strict` で確認します。[CI の検証手順](testing.md) も参照してください。

実クレート11件の共通 YAML は152ケース。Rust は152件、生成された TypeScript は152件が成功した。別の6件を含む `test-cases.yml` は仕様例であり、両側の対象外。通常の Vitest 合計169件には漸化式の検証など生成テスト以外の17件も含まれる。

| 手書きモジュール | 公開関数数 | 生成テストで呼ばれた数 | 主な用途 |
| --- | ---: | ---: | --- |
| algebraic_dto | 46 | 32 | 有理数、記号式、複素数 |
| concrete_math_manual | 14 | 0 | 総和、漸化式、有限差分 |
| solver_manual | 15 | 0 | 多項式の求根と四則演算 |
| special_functions | 5 | 0 | 特殊関数の独立したエクスポート |
| 合計 | 80 | 32 | |

### 画面とテストの経路

- 多項式の有理数係数の求根は、画面と共通 YAML の双方が `PolynomialApi::solve_rational` を使用する。係数は定数項から順に CSV で指定する。戻り値は根ごとの文字列と LaTeX を含む JSON 配列。重根も個別に残す。従来の複素数 DTO 用 API は互換性のため残している。
- 通常の API 経路で Inspector が TypeScript テストを生成できない構造体を指定すると、対象の YAML と関数名を含むエラーで停止する。クレートの公開 API または登録された型 API を指定する。
- 等差等比級数の整数入力は、SDK が `ConcreteMathApi::arithmetic_geometric_sum` を呼ぶ。係数が i32 に収まらない場合や分数、変数を含む場合は記号式の DTO を扱う従来の経路を使う。整数 API の上限は n = 10000。
- 特殊関数5件の共通 YAML は画面の SDK と同じ `WasmConcreteMathApi.sf_*` を呼ぶ。手書きの自由関数は別経路。通常の API の有限な f64 の期待値には Rust と同じ絶対・相対許容誤差を使う。
- 漸化式の SDK は右辺の係数を受け取る。`solve_recurrence_symbolic` が左辺形式に変換してから Rust の記号計算に渡す。非斉次項の符号は変えない。`web-app/src/__tests__/recurrence.test.ts` で斉次・非斉次の偶数項と奇数項を記号解、数値解、逐次計算で検証する。この2件は手書き WASM を対象とし、生成テストの集計には含まれない。
