# テストと CI

## 変更に応じてテストを追加する

| 対象 | 確認方法 |
| --- | --- |
| 数学アルゴリズム | Rust の単体テスト。正常値、境界値、失敗条件、復元や逆演算などの性質を確認 |
| 公開 API | `rust-crate/integration-tests/test_cases/<crate>.yml` にケースを追加し、Inspector で両言語のテストを更新 |
| DTO と SDK | `web-app/src/__tests__` で実際の WASM を使い、形、精度、異常時の挙動を確認 |
| 表示と操作 | `src/__tests__/react` に jsdom テストを置き、操作後の表示とエラーを確認 |
| 保存形式・互換 API | 旧形式の入力を残し、移行前後で同じ値を取り出せることを確認 |

例として [行列の契約テスト](../web-app/src/__tests__/linalg/matrixContract.test.ts) では二重転置、逆行列との積、特異行列と次元不一致を確認する。
浮動小数点の許容誤差は個別の演算に合わせ、有理数は分子と分母を直接比較する。

## ローカルでの検証

リポジトリ直下から実行する。初回は [環境準備](../README.md) を参照する。
`npm ci` は依存関係を入れ直す。生成結果を確認する前に作業中の差分を把握しておく。

```bash
node scripts/check-size.mjs HEAD
(cd web-app && npm ci && npm test)

cd rust-crate
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets
cargo test --locked --workspace --no-fail-fast
cargo run --locked -p inspector -- dev
cd ..
git status --short --untracked-files=all

cd web-app
npm run lint
npm run typecheck
npm run audit:wasm -- --strict
npm test -- src/__tests__
npm exec -- next build
```

- `node scripts/check-size.mjs` は全体、末尾に比較元の Git ref を付けると変更分と未追跡ファイルが対象。Rust、JS/TS、CSS、Python、シェルの手書きコードを数える。300行超過は警告のみ。
- Web の開発・通常ビルドは Inspector を先に実行する。上記のビルドは直前に生成したものを使う。Google Fonts の取得にはネットワークが必要。
- strict 監査は共通 YAML の関数別件数と成功した生成テスト、Rust ランナーの分岐を照合する。Rust の実行や引数・期待値の一致までは確認しない。[監査範囲](wasm-test-audit.md) も参照する。

## CI で差分が出た場合

GitHub Actions は main 宛ての PR と main への push で動く。Rust 全体、エラー定義の再生成、Web と SDK を別ジョブで検証する。

1. コミット済み SDK のテストだけが失敗する場合は、生成物の更新漏れやローカル依存の参照先を調べる。
2. CI では Inspector を2回実行し、各回で追跡済みの変更・削除と未追跡ファイルを調べる。差分があれば生成元を修正して再生成し、必要な生成物もコミットする。
3. `wasm_lib_bg.wasm` は Cargo の絶対パスを含むため、同一ランナーでの2回の生成結果を SHA-256 で比較する。保存済みバイナリの動作は生成前のテストで確認する。未テストの経路を含むバイナリの完全な同一性は保証しない。
4. 再生成後の SDK は strict 監査と手書きテストを組み合わせて確認する。失敗した場合は同じ YAML の Rust 結果、SDK の型変換、画面の入力順に切り分ける。
