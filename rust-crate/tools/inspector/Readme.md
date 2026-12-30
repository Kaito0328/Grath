# Inspector CLI コマンドリファレンス

Inspector は、Rust コードの解析、テストケース生成、Notion 同期を行う CLI ツールです。

## 基本的な使い方

プロジェクトルート（`rust-crate`）で以下の形式で実行します。

```bash
cargo run -p inspector -- <サブコマンド> [オプション]
```

最頻出の開発フローは「サブコマンド省略（= dev パイプライン）」です。

```bash
# dev パイプライン（生成系を一気に更新）
cargo run -p inspector --

# 特定クレートだけ
cargo run -p inspector -- -n algebraic

# Notion も含めてフル同期
cargo run -p inspector -- full
```

頻繁に使う場合はバイナリ化も推奨です。

```bash
cd rust-crate
cargo build -p inspector --release
./target/release/inspector --help
```

## サブコマンド一覧

### 0. `dev` (default)

生成系をまとめて更新します（`inspector` 単体と同じ動作）。

実行内容:

1. API spec を生成し、単一 crate の指定時は公開 marker を検証する。
2. WASM の依存関係とフロントエンドのエラー定義を同期する。
3. Rust テストランナーと共通 dispatcher を更新する。
4. WASM ソースと対応する DTO export を生成し、wasm-pack でビルドする。
5. 手書き SDK のひな型を同期し、TypeScript wrapper、API、テストを生成する。

`-n` は個別ファイルの生成対象を絞る。dispatcher や SDK の共通 export は他の crate の登録も維持する。

```bash
cargo run -p inspector --
cargo run -p inspector -- dev
cargo run -p inspector -- dev -n algebraic
```

### 0.5. `full`

`dev` + Notion 同期/取得（`NOTION_API_KEY` がある場合）まで実行します。

```bash
cargo run -p inspector -- full
cargo run -p inspector -- full -n algebraic
```

### 1. `spec`

Rust コードを解析し、API 仕様書（JSON）を生成します。

- **概要**: `crates/` 以下のコードを解析し、構造体や関数の情報を抽出して JSON ファイルに保存します。
- **オプション**:
- `-n, --crate-name <NAME>`: 特定のクレートのみ対象にする（省略時は設定ファイルの全ターゲット）。
- `--source-dir <PATH>`: ソースディレクトリ（デフォルト: `crates`）。
- `--output-dir <PATH>`: 出力先ディレクトリ（デフォルト: `api-specs`）。

```bash
# 全対象クレートのJSONを生成
cargo run -p inspector -- spec

# 'algebraic' クレートのみ生成
cargo run -p inspector -- spec -n algebraic

```

### 2. `runner`

生成された API 仕様書（JSON）を元に、テストランナーコードを生成します。

- **概要**: JSON を読み込み、各関数を動的に呼び出すための Rust コード (`runner_xxx.rs` と `mod.rs`) を生成します。
- **オプション**:
- `-n, --crate-name <NAME>`: 特定のクレートのみ対象にする。
- `--specs-dir <PATH>`: JSON ファイルの場所（デフォルト: `api-specs`）。
- `--output-dir <PATH>`: 生成コードの出力先（デフォルト: `integration-tests/tests/common`）。

```bash
cargo run -p inspector -- runner

```

### 3. `fetch-tests`

Notion からテストケースを取得し、YAML ファイルとして保存します。

- **概要**: Notion の `TestCases` データベースからデータを取得し、`integration-tests/test_cases/` に YAML ファイル (`algebraic.yml` 等) として保存します。
- **オプション**:
- `--output-dir <PATH>`: 出力先ディレクトリ（デフォルト: `integration-tests/test_cases`）。

```bash
cargo run -p inspector -- fetch-tests

```

### 4. `push-tests`

ローカルの YAML ファイルを Notion にアップロードします。

- **概要**: `integration-tests/test_cases/` 以下の YAML ファイルを読み込み、Notion の `TestCases` データベースに新規登録します（重複チェックあり）。AI に生成させたテストケースを Notion に反映させる際に使用します。
- **オプション**:
- `--input-dir <PATH>`: 入力元ディレクトリ（デフォルト: `integration-tests/test_cases`）。

```bash
cargo run -p inspector -- push-tests

```

### 5. `sync`

API 仕様書（JSON）の内容を Notion に同期します。

- **概要**: 構造体や関数の定義情報を Notion の `Types` / `Functions` データベースに反映します。
- **オプション**:
- `-n, --crate-name <NAME>`: **(必須)** 同期するクレート名。
- `--specs-dir <PATH>`: JSON ファイルの場所（デフォルト: `api-specs`）。

```bash
# 'algebraic' クレートの情報をNotionに同期
cargo run -p inspector -- sync -n algebraic

```

### 6. `wasm-gen`

JSON spec から wasm クレート（`rust-crate/wasm/src`）のソースを生成します。

```bash
cargo run -p inspector -- wasm-gen
cargo run -p inspector -- wasm-gen -n algebraic
```

### 7. `wasm-build`

wasm-pack で wasm パッケージをビルドします。

```bash
cargo run -p inspector -- wasm-build
```

### 8. `ts`

JSON spec から TypeScript wrapper を生成します。

```bash
cargo run -p inspector -- ts
cargo run -p inspector -- ts -n algebraic
```

### 8.5. `ts-api`

SDK のランタイムと対応する API クラスを生成し、[手書き互換 API](../../../docs/client-sdk-boundary.md) を同期します。

```bash
cargo run -p inspector -- ts-api -n algebraic
```

### 9. `ts-test`

YAML test_cases から TypeScript テスト（vitest）を生成します。

```bash
cargo run -p inspector -- ts-test
cargo run -p inspector -- ts-test -n algebraic
```

### 9.5. `error-messages`

Rust のエラー enum（thiserror + AsRefStr）から、フロントエンド用の
「error code → 表示メッセージ」マップ（`.generated.ts`）を生成します。

出力先はデフォルトで以下です。

- 通常クレート: `../web-app/src/features/<crate>/config/errorCodeMessages.generated.ts`
- common クレート: `../web-app/src/shared/errors/commonErrorCodeMessages.generated.ts`

また、対応する「手編集用」設定ファイルが存在しない場合は、テンプレを自動生成します（既存ファイルは上書きしません）。

- 通常クレート: `../web-app/src/features/<crate>/config/errorCodeMessages.ts`（common との合成 + overrides + `<crate>ErrorToDisplayMessage` ラッパ）
- common クレート: `../web-app/src/shared/errors/commonErrorCodeMessages.ts`（generated + overrides の合成）

```bash
cargo run -p inspector -- error-messages -n algebraic

# common だけ更新
cargo run -p inspector -- error-messages -n common
```

### 10. `test`

Notion からテストケースを取得してから integration-tests を実行します。

```bash
cargo run -p inspector -- test
```

---

## 設定ファイル

既定の設定は [rust-crate/inspector_config.json](../../inspector_config.json) にあります。
`target_crates` が空の場合は crate を自動検出します。共通 YAML のファイル名も対象に加え、`ignored_crates` を除外します。
WASM パッケージと TS の出力先は CLI の `--output-dir`、設定の `paths`、既定値の順に決まります。相対パスは rust-crate が基準です。

## 変更内容と担当モジュール

| 変更内容 | src 内の編集先 |
| --- | --- |
| オプションとコマンドの振り分け | `cli.rs`、`main.rs` |
| 一括実行の順番、単一 crate の検証、runner の登録 | `pipeline.rs` |
| WASM の依存関係、モジュール登録、ビルド | `pipeline/wasm.rs` |
| SDK 同期、公開名、TS 生成の呼び出し | `pipeline/sdk.rs`、`pipeline/bindings.rs`、`pipeline/typescript.rs` |
| AST 走査、属性、marker、非対応項目の記録 | `parser.rs`、`parser/` |
| 境界型の解釈、登録、変換方式の選択 | `codec/type_model.rs`、`codec/report.rs`、`codec/registry.rs` とその子モジュール |
| WASM の出力 | `wasm_gen/`、手書き DTO 対応は `wasm_dto_gen/` |
| TS の型と API の出力 | `ts_gen/`、`ts_api_gen.rs`、`ts_api_gen/runtime.rs` |
| YAML に基づく Rust と TS のテスト生成 | `test_gen.rs` と `test_gen/`、`ts_test_gen.rs` と `ts_test_gen/` |

公開 API の追加方法と境界型の扱いは [新クレート追加手順](../../../docs/adding-a-crate-e2e.md) を参照してください。
Type API の対象型と依存先の型は `CodecRegistry` に登録します。DTO は明示指定を確認し、コレクションは要素型を含めて判定します。
従来の文字列 API と手書き DTO 用の変換は互換性のため独立しています。

## 生成器を修正したときの確認

`rust-crate` で次を実行します。変換仕様を維持する変更では、実行前後で生成物の差分を確認します。

```bash
cargo test --locked -p inspector
cargo run --locked -p inspector -- dev
cargo test --locked -p integration-tests
cd ../web-app
npm test
npm run audit:wasm -- --strict
```

再現性と手書き WASM の検証範囲は [テストと CI](../../../docs/testing.md) を参照してください。
