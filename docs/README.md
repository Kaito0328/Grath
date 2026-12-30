# Grath ドキュメント

| 文書 | 用途 |
| --- | --- |
| [設計規約](architecture.md) | 依存方向、ファイルの分割、UI と計算の境界 |
| [検証手順](testing.md) | テスト選択、生成物の確認、CI の再現 |
| [新クレート追加手順](adding-a-crate-e2e.md) | Rust API から WASM、SDK、テストまでを生成する手順 |
| [行列分解の DTO](linalg-decomposition.md) | 数値と厳密計算の入力、結果の読み方、対応範囲 |
| [Inspector](../rust-crate/tools/inspector/Readme.md) | コマンドと生成器の担当モジュール |
| [SDK の責務境界](client-sdk-boundary.md) | generated SDK と static scaffold の所有範囲 |
| [WASM API パイプライン計画](wasm-api-pipeline-refactor-plan.md) | アーキテクチャ、実装済み事項、残る DTO 移行 |
| [WASM と共通 YAML のテスト範囲](wasm-test-audit.md) | 生成テストの件数と手書き関数の呼び出しを照合する手順 |
| [LTI の設計と動作確認](lti-roadmap.md) | 線図と各解析画面の確認手順 |
| [Vercel デプロイ](deploy-vercel.md) | 生成済み WASM を利用するデプロイ設定 |
| [GitHub ブランチ保護](github-branch-protection.md) | GitHub を使う場合の任意の CI/保護設定 |

日常の開発では、root の [README](../README.md) を入口にし、crate 追加時だけ「新クレート追加手順」を参照してください。

[復元記録](recovery-plan.md) とパイプライン計画の過去の調査結果は履歴資料です。現在の規約と検証方法は上記の設計規約・検証手順を参照してください。
