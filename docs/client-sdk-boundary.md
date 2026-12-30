# Client SDK Boundary

`web-app/generated/client-sdk` is the SDK consumed by the current Next.js app.

The inspector owns low-level generated files in this SDK:

- `src/wrappers/*.ts`
- `src/tests/*.test.ts`
- `wasm-pkg/*`

The static SDK scaffold under `rust-crate/tools/inspector/static-sdk/client-sdk`
owns package-level and high-level hand-written files:

- `package.json`
- `src/index.ts`
- `src/api/*.ts`

This ownership is the current compatibility mode. If existing UI compatibility
is not required, `src/api/*.ts` should be removed from the static overwrite
allowlist and the generated safe API layer should become authoritative.

Static TypeScript files begin with `// @ts-nocheck` because they intentionally
reference generated-only modules. Inspector removes that directive when it
copies them to the generated SDK, where normal type checking applies. For every
other file, the static scaffold is only a bootstrap source for files that are
missing from the generated SDK. In particular, static sync must not overwrite
generated crate wrappers, generated tests, or `wasm-pkg`.

This keeps hand-written helpers and generated API surfaces separate:

- Generated wrappers, including the algebraic DTO bindings, are recreated from
  `rust-crate/api-specs`.
- High-level API facades in `src/api/*.ts` remain hand-written compatibility
  surfaces until the generated safe API layer reaches feature parity.
- Type API classes such as `RationalMatrix` are generated from `type_apis`.
- Legacy crate-level facades such as `LinalgApi` remain as compatibility
  surfaces while screens still call string-boundary functions.
- New APIs should prefer typed marker APIs (`GrathTypeApi` or
  `GrathCrateApi`) over adding more hand-written string parse/format methods.

`web-app/generated/client-sdk` is the only SDK output target. The repository
does not maintain a second root-level SDK workspace.

## 型付きの計算結果を使う

SDK 初期化後、公開エントリから生成クラスを読み込む。画面用に Rust と同じ型を再定義する必要はない。

```ts
import { ExactPolynomial, SamplePair, StatSample } from "@my-project/client-sdk";

const { roots } = ExactPolynomial.fromDto({ coefficients: ["1/2", "-1", "1/2"] }).solve();
const stats = StatSample.fromDto({ data: [1, 2, 3] }).describe();
const fit = SamplePair.fromDto({ x: [1, 2, 3], y: [2, 4, 6] }).simpleLinearRegression();
```

- 多項式の係数は定数項から昇べき順に渡す。分数は文字列で保持し、解は重複を含む `{ text, latex }` の配列で返す。
- 統計の検定結果で自由度や信頼区間などが定義されない場合、直接の数値 DTO では `NaN`、従来の JSON では `null`、画面用の `StatisticsApi` では `undefined` になる。
- `RegressionData`、`MixtureData`、`BayesianData` などは行列を行ごとの配列で受け取る。`KalmanStep` は予測と補正を一回実行し、`KalmanSeries` は観測列全体を処理する。
- 互換用の `PolynomialSolverHelper.solveRationalFormatted` と `StatisticsApi` の記述統計・検定・単回帰は型付き API を利用する。従来の Rust 文字列 API も同じ計算処理を呼び出す。既存の乱数生成、SVG、手動 WASM の互換関数は引き続き利用できる。
