use clap::{Parser, Subcommand};
use inspector_lib::{
    DEFAULT_CRATES_DIR, DEFAULT_RUNNER_DIR, DEFAULT_SPECS_DIR, DEFAULT_TEST_CASES_DIR,
};
#[derive(Parser)]
#[command(name = "inspector")]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Option<Commands>,

    /// Target crate name. If omitted, uses config targets.
    #[arg(short = 'n', long, global = true)]
    pub(crate) crate_name: Option<String>,

    #[arg(
        short = 'c',
        long,
        global = true,
        default_value = "inspector_config.json"
    )]
    pub(crate) config: String,
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    /// Run the standard generation pipeline (default)
    Dev,

    /// Run the standard generation pipeline + Notion sync/fetch (if env is set)
    Full,

    /// Generate JSON specs from Rust crates
    Spec {
        #[arg(long, default_value = DEFAULT_CRATES_DIR)]
        source_dir: String,
        #[arg(long, default_value = DEFAULT_SPECS_DIR)]
        output_dir: String,
    },

    Sync {
        #[arg(long, default_value = DEFAULT_SPECS_DIR)]
        specs_dir: String,
    },

    /// Generate Rust test runners from JSON specs
    Runner {
        #[arg(long, default_value = DEFAULT_SPECS_DIR)]
        specs_dir: String,
        #[arg(long, default_value = DEFAULT_RUNNER_DIR)]
        output_dir: String,
    },

    FetchTests {
        #[arg(long, default_value = DEFAULT_TEST_CASES_DIR)]
        output_dir: String,
    },

    PushTests {
        #[arg(long, default_value = DEFAULT_TEST_CASES_DIR)]
        input_dir: String,
    },

    Test {
        #[arg(long, default_value = DEFAULT_TEST_CASES_DIR)]
        output_dir: String,
    },

    /// Generate wasm crate source (rust-crate/wasm/src)
    WasmGen {
        #[arg(long, default_value = DEFAULT_SPECS_DIR)]
        specs_dir: String,
        // wasm生成自体は一時的なソースコード生成なので、デフォルトは内部のwasmクレートでOK
        #[arg(long, default_value = "wasm/src")]
        output_dir: String,
    },

    /// Build wasm package via wasm-pack
    WasmBuild {
        #[arg(long, default_value = "wasm")]
        crate_dir: String,

        // ★追加: ビルド成果物(pkg)の出力先 (Option)
        #[arg(long)]
        output_dir: Option<String>,
    },

    /// Generate TypeScript wrappers
    Ts {
        #[arg(long, default_value = DEFAULT_SPECS_DIR)]
        specs_dir: String,

        // ★変更: default_valueを削除し Option<String> に変更
        #[arg(long)]
        output_dir: Option<String>,
    },

    /// Generate high-level TypeScript safe APIs (JS-value-only)
    TsApi {
        #[arg(long, default_value = DEFAULT_SPECS_DIR)]
        specs_dir: String,

        #[arg(long)]
        output_dir: Option<String>,
    },

    /// Generate TypeScript tests from YAML cases
    TsTest {
        #[arg(long, default_value = DEFAULT_SPECS_DIR)]
        specs_dir: String,
        #[arg(long, default_value = DEFAULT_TEST_CASES_DIR)]
        cases_dir: String,

        // ★変更: default_valueを削除し Option<String> に変更
        #[arg(long)]
        output_dir: Option<String>,
    },

    /// Generate frontend error-code message maps (.generated.ts)
    ErrorMessages {
        #[arg(long, default_value = DEFAULT_SPECS_DIR)]
        specs_dir: String,

        /// Output file path (workspace-relative). Defaults to web-app algebraic config.
        #[arg(long)]
        output_file: Option<String>,
    },
}
