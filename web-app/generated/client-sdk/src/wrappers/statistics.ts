/* eslint-disable */
/* tslint:disable */
// --- Auto-generated TypeScript Wrapper (wasm class bindings) ---

export type StatisticsModule = typeof import("wasm-lib");

let wasm: StatisticsModule | null = null;

export function setWasm(module: StatisticsModule) {
    wasm = module;
}

export function setWasmFromWasmLib(wasmLib: unknown) {
    setWasm(wasmLib as StatisticsModule);
}

function getWasm(): StatisticsModule {
    if (!wasm) {
        throw new Error("wasm module is not set for Statistics. Call setWasmFromWasmLib() after wasm initialization.");
    }
    return wasm;
}

export type KalmanStepValueDto =
  {
    state: number[];
    covariance: number[][];
    f: number[][];
    h: number[][];
    q: number[][];
    r: number[][];
    observation: number[];
  };

export type KalmanStepResultDto =
  {
    filtered_covariance: number[][];
    filtered_state: number[];
    innovation: number[];
    innovation_covariance: number[][];
    kalman_gain: number[][];
    predicted_covariance: number[][];
    predicted_state: number[];
  };

export type LinearSystemValueDto =
  {
    a: number[][];
    b: number[];
  };

export type RegressionDataValueDto =
  {
    x: number[][];
    y: number[];
  };

export type KalmanSeriesValueDto =
  {
    initial_x: number[];
    initial_p: number[][];
    f: number[][];
    h: number[][];
    q: number[][];
    r: number[][];
    observations: number[][];
  };

export type MixtureDataValueDto =
  {
    data: number[][];
  };

export type BayesianDataValueDto =
  {
    y: number[];
    h: number[][];
    prior_mean: number[];
    prior_cov: number[][];
    noise_cov: number[][];
  };

export type BayesianPrecisionDataValueDto =
  {
    y: number[];
    h: number[][];
    prior_mean: number[];
    prior_precision: number[][];
    noise_cov: number[][];
  };

export type BayesianEmDataValueDto =
  {
    y: number[];
    h: number[][];
  };

export type DescriptiveStatsDto =
  {
    mean: number;
    median: number;
    variance: number;
    std_dev: number;
    skewness: number;
    kurtosis: number;
    range: number;
    q1: number;
    q3: number;
    iqr: number;
    n: number | string;
  };

export type TestResultDto =
  {
    stat: number;
    p_value: number;
    df1: number;
    df2: number;
    ci_lower: number;
    ci_upper: number;
    effect: number;
    n1: number | string;
    n2: number | string;
    method: string;
    tail: string;
  };

export type RegressionResultDto =
  {
    intercept: number;
    slope: number;
    r_squared: number;
    coefficients: number[];
    residuals: number[];
  };

export type LogisticRegressionDto =
  {
    coefficients: number[];
    probabilities: number[];
    predictions: number[];
  };

export type KalmanFilterRunDto =
  {
    states: number[][];
    covariance_diagonals: number[][];
  };

export type GaussianMixtureFitDto =
  {
    weights: number[];
    means: number[][];
    covariance_diagonals: number[][];
    assignments: Array<number | string>;
    log_likelihood: number;
  };

export type RegularizedRegressionDto =
  {
    coefficients: number[];
    residuals: number[];
  };

export type BayesianPosteriorDto =
  {
    posterior_mean: number[];
    posterior_covariance: number[][];
  };

export type BayesianEmDto =
  {
    prior_mean: number[];
    prior_covariance: number[][];
    noise_covariance: number[][];
  };

export type StatSampleValueDto =
  {
    data: number[];
  };

export type SamplePairValueDto =
  {
    x: number[];
    y: number[];
  };

export type SampleGroupsValueDto =
  {
    groups: number[][];
  };

export type CountTableValueDto =
  {
    table: Array<Array<number | string>>;
  };

export type GoodnessOfFitValueDto =
  {
    obs: number[];
    exp: number[];
  };

export type ProportionValueDto =
  {
    successes: number | string;
    n: number | string;
  };

export type ProportionPairValueDto =
  {
    x1: number | string;
    n1: number | string;
    x2: number | string;
    n2: number | string;
  };

type TypeApiWasmBindings = {
    kalman_step_advance(value: unknown): KalmanStepResultDto;
    linear_system_ols_solve_linear_system(value: unknown): RegularizedRegressionDto;
    regression_data_ridge_regression(value: unknown, alpha: number): RegularizedRegressionDto;
    regression_data_lasso_regression(value: unknown, alpha: number, max_iter: number, tol: number): RegularizedRegressionDto;
    regression_data_logistic_regression(value: unknown, alpha: number, max_iter: number): LogisticRegressionDto;
    kalman_series_kalman_filter(value: unknown): KalmanFilterRunDto;
    mixture_data_gmm_fit(value: unknown, k: number, max_iter: number, tol: number): GaussianMixtureFitDto;
    bayesian_data_bayesian_estimation(value: unknown): BayesianPosteriorDto;
    bayesian_precision_data_bayesian_estimation_with_precision(value: unknown): BayesianPosteriorDto;
    bayesian_em_data_bayesian_em(value: unknown, max_iter: number, tol: number): BayesianEmDto;
    stat_sample_describe(value: unknown): DescriptiveStatsDto;
    stat_sample_one_sample_t_test(value: unknown, mu0: number, tail: string, alpha: number): TestResultDto;
    sample_pair_two_sample_t_test(value: unknown, pooled: boolean, tail: string, alpha: number): TestResultDto;
    sample_pair_f_test(value: unknown, tail: string, alpha: number): TestResultDto;
    sample_pair_pearson_correlation(value: unknown, tail: string, alpha: number): TestResultDto;
    sample_pair_mann_whitney_u(value: unknown, tail: string, continuity: boolean): TestResultDto;
    sample_pair_wilcoxon_signed_rank(value: unknown, tail: string, continuity: boolean): TestResultDto;
    sample_pair_simple_linear_regression(value: unknown): RegressionResultDto;
    sample_groups_one_way_anova(value: unknown, tail: string): TestResultDto;
    sample_groups_kruskal_wallis(value: unknown, tail: string): TestResultDto;
    count_table_chisq_independence(value: unknown, tail: string): TestResultDto;
    goodness_of_fit_chisq_gof(value: unknown, tail: string): TestResultDto;
    proportion_z_test_proportion(value: unknown, p0: number, tail: string, alpha: number): TestResultDto;
    proportion_pair_z_test_two_proportions(value: unknown, tail: string): TestResultDto;
};

function getTypeApiWasm(): StatisticsModule & TypeApiWasmBindings {
    return getWasm() as StatisticsModule & TypeApiWasmBindings;
}

function normalizeDtoValue<T>(value: T): T {
    if (value instanceof Map) {
        return Object.fromEntries(Array.from(value.entries(), ([key, item]) => [String(key), normalizeDtoValue(item)])) as T;
    }
    if (Array.isArray(value)) {
        return value.map((item) => normalizeDtoValue(item)) as T;
    }
    if (value && typeof value === "object" && !ArrayBuffer.isView(value)) {
        return Object.fromEntries(Object.entries(value as Record<string, unknown>).map(([key, item]) => [key, normalizeDtoValue(item)])) as T;
    }
    return value;
}

export class KalmanStep {
    private constructor(private readonly raw: KalmanStepValueDto) {}

    static fromDto(value: KalmanStepValueDto): KalmanStep {
        return new KalmanStep(value);
    }

    toDto(): KalmanStepValueDto {
        return this.raw;
    }

    advance(): KalmanStepResultDto {
        return normalizeDtoValue(getTypeApiWasm().kalman_step_advance(this.raw));
    }

}

export class LinearSystem {
    private constructor(private readonly raw: LinearSystemValueDto) {}

    static fromDto(value: LinearSystemValueDto): LinearSystem {
        return new LinearSystem(value);
    }

    toDto(): LinearSystemValueDto {
        return this.raw;
    }

    olsSolveLinearSystem(): RegularizedRegressionDto {
        return normalizeDtoValue(getTypeApiWasm().linear_system_ols_solve_linear_system(this.raw));
    }

}

export class RegressionData {
    private constructor(private readonly raw: RegressionDataValueDto) {}

    static fromDto(value: RegressionDataValueDto): RegressionData {
        return new RegressionData(value);
    }

    toDto(): RegressionDataValueDto {
        return this.raw;
    }

    ridgeRegression(alpha: number): RegularizedRegressionDto {
        return normalizeDtoValue(getTypeApiWasm().regression_data_ridge_regression(this.raw, alpha));
    }

    lassoRegression(alpha: number, max_iter: number, tol: number): RegularizedRegressionDto {
        return normalizeDtoValue(getTypeApiWasm().regression_data_lasso_regression(this.raw, alpha, max_iter, tol));
    }

    logisticRegression(alpha: number, max_iter: number): LogisticRegressionDto {
        return normalizeDtoValue(getTypeApiWasm().regression_data_logistic_regression(this.raw, alpha, max_iter));
    }

}

export class KalmanSeries {
    private constructor(private readonly raw: KalmanSeriesValueDto) {}

    static fromDto(value: KalmanSeriesValueDto): KalmanSeries {
        return new KalmanSeries(value);
    }

    toDto(): KalmanSeriesValueDto {
        return this.raw;
    }

    kalmanFilter(): KalmanFilterRunDto {
        return normalizeDtoValue(getTypeApiWasm().kalman_series_kalman_filter(this.raw));
    }

}

export class MixtureData {
    private constructor(private readonly raw: MixtureDataValueDto) {}

    static fromDto(value: MixtureDataValueDto): MixtureData {
        return new MixtureData(value);
    }

    toDto(): MixtureDataValueDto {
        return this.raw;
    }

    gmmFit(k: number, max_iter: number, tol: number): GaussianMixtureFitDto {
        return normalizeDtoValue(getTypeApiWasm().mixture_data_gmm_fit(this.raw, k, max_iter, tol));
    }

}

export class BayesianData {
    private constructor(private readonly raw: BayesianDataValueDto) {}

    static fromDto(value: BayesianDataValueDto): BayesianData {
        return new BayesianData(value);
    }

    toDto(): BayesianDataValueDto {
        return this.raw;
    }

    bayesianEstimation(): BayesianPosteriorDto {
        return normalizeDtoValue(getTypeApiWasm().bayesian_data_bayesian_estimation(this.raw));
    }

}

export class BayesianPrecisionData {
    private constructor(private readonly raw: BayesianPrecisionDataValueDto) {}

    static fromDto(value: BayesianPrecisionDataValueDto): BayesianPrecisionData {
        return new BayesianPrecisionData(value);
    }

    toDto(): BayesianPrecisionDataValueDto {
        return this.raw;
    }

    bayesianEstimationWithPrecision(): BayesianPosteriorDto {
        return normalizeDtoValue(getTypeApiWasm().bayesian_precision_data_bayesian_estimation_with_precision(this.raw));
    }

}

export class BayesianEmData {
    private constructor(private readonly raw: BayesianEmDataValueDto) {}

    static fromDto(value: BayesianEmDataValueDto): BayesianEmData {
        return new BayesianEmData(value);
    }

    toDto(): BayesianEmDataValueDto {
        return this.raw;
    }

    bayesianEm(max_iter: number, tol: number): BayesianEmDto {
        return normalizeDtoValue(getTypeApiWasm().bayesian_em_data_bayesian_em(this.raw, max_iter, tol));
    }

}

export class StatSample {
    private constructor(private readonly raw: StatSampleValueDto) {}

    static fromDto(value: StatSampleValueDto): StatSample {
        return new StatSample(value);
    }

    toDto(): StatSampleValueDto {
        return this.raw;
    }

    describe(): DescriptiveStatsDto {
        return normalizeDtoValue(getTypeApiWasm().stat_sample_describe(this.raw));
    }

    oneSampleTTest(mu0: number, tail: string, alpha: number): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().stat_sample_one_sample_t_test(this.raw, mu0, tail, alpha));
    }

}

export class SamplePair {
    private constructor(private readonly raw: SamplePairValueDto) {}

    static fromDto(value: SamplePairValueDto): SamplePair {
        return new SamplePair(value);
    }

    toDto(): SamplePairValueDto {
        return this.raw;
    }

    twoSampleTTest(pooled: boolean, tail: string, alpha: number): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().sample_pair_two_sample_t_test(this.raw, pooled, tail, alpha));
    }

    fTest(tail: string, alpha: number): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().sample_pair_f_test(this.raw, tail, alpha));
    }

    pearsonCorrelation(tail: string, alpha: number): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().sample_pair_pearson_correlation(this.raw, tail, alpha));
    }

    mannWhitneyU(tail: string, continuity: boolean): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().sample_pair_mann_whitney_u(this.raw, tail, continuity));
    }

    wilcoxonSignedRank(tail: string, continuity: boolean): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().sample_pair_wilcoxon_signed_rank(this.raw, tail, continuity));
    }

    simpleLinearRegression(): RegressionResultDto {
        return normalizeDtoValue(getTypeApiWasm().sample_pair_simple_linear_regression(this.raw));
    }

}

export class SampleGroups {
    private constructor(private readonly raw: SampleGroupsValueDto) {}

    static fromDto(value: SampleGroupsValueDto): SampleGroups {
        return new SampleGroups(value);
    }

    toDto(): SampleGroupsValueDto {
        return this.raw;
    }

    oneWayAnova(tail: string): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().sample_groups_one_way_anova(this.raw, tail));
    }

    kruskalWallis(tail: string): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().sample_groups_kruskal_wallis(this.raw, tail));
    }

}

export class CountTable {
    private constructor(private readonly raw: CountTableValueDto) {}

    static fromDto(value: CountTableValueDto): CountTable {
        return new CountTable(value);
    }

    toDto(): CountTableValueDto {
        return this.raw;
    }

    chisqIndependence(tail: string): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().count_table_chisq_independence(this.raw, tail));
    }

}

export class GoodnessOfFit {
    private constructor(private readonly raw: GoodnessOfFitValueDto) {}

    static fromDto(value: GoodnessOfFitValueDto): GoodnessOfFit {
        return new GoodnessOfFit(value);
    }

    toDto(): GoodnessOfFitValueDto {
        return this.raw;
    }

    chisqGof(tail: string): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().goodness_of_fit_chisq_gof(this.raw, tail));
    }

}

export class Proportion {
    private constructor(private readonly raw: ProportionValueDto) {}

    static fromDto(value: ProportionValueDto): Proportion {
        return new Proportion(value);
    }

    toDto(): ProportionValueDto {
        return this.raw;
    }

    zTestProportion(p0: number, tail: string, alpha: number): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().proportion_z_test_proportion(this.raw, p0, tail, alpha));
    }

}

export class ProportionPair {
    private constructor(private readonly raw: ProportionPairValueDto) {}

    static fromDto(value: ProportionPairValueDto): ProportionPair {
        return new ProportionPair(value);
    }

    toDto(): ProportionPairValueDto {
        return this.raw;
    }

    zTestTwoProportions(tail: string): TestResultDto {
        return normalizeDtoValue(getTypeApiWasm().proportion_pair_z_test_two_proportions(this.raw, tail));
    }

}

export function sampleNormal(mean: number, std: number, n: number): string {
    return getWasm().WasmStatisticsApi.sample_normal(mean, std, n);
}

export function sampleT(df: number, n: number): string {
    return getWasm().WasmStatisticsApi.sample_t(df, n);
}

export function sampleChisq(df: number, n: number): string {
    return getWasm().WasmStatisticsApi.sample_chisq(df, n);
}

export function sampleF(df1: number, df2: number, n: number): string {
    return getWasm().WasmStatisticsApi.sample_f(df1, df2, n);
}

export function sampleBinomial(n_trials: number | bigint, p: number, n_samples: number): string {
    return getWasm().WasmStatisticsApi.sample_binomial((typeof n_trials === "bigint" ? n_trials : BigInt(Math.trunc(Number(n_trials)))), p, n_samples);
}

export function samplePoisson(lambda: number, n: number): string {
    return getWasm().WasmStatisticsApi.sample_poisson(lambda, n);
}

export function addGaussianNoise(data_csv: string, std: number): string {
    return getWasm().WasmStatisticsApi.add_gaussian_noise(data_csv, std);
}

export function addOutliers(data_csv: string, count: number, min_val: number, max_val: number): string {
    return getWasm().WasmStatisticsApi.add_outliers(data_csv, count, min_val, max_val);
}

export function getNormalPdfSvg(mean: number, std: number, width: number, height: number): string {
    return getWasm().WasmStatisticsApi.get_normal_pdf_svg(mean, std, width, height);
}

export function getTPdfSvg(df: number, width: number, height: number): string {
    return getWasm().WasmStatisticsApi.get_t_pdf_svg(df, width, height);
}

export function getChisqPdfSvg(df: number, width: number, height: number): string {
    return getWasm().WasmStatisticsApi.get_chisq_pdf_svg(df, width, height);
}

export function getFPdfSvg(df1: number, df2: number, width: number, height: number): string {
    return getWasm().WasmStatisticsApi.get_f_pdf_svg(df1, df2, width, height);
}

export function getBinomialPmfSvg(n: number | bigint, p: number, width: number, height: number): string {
    return getWasm().WasmStatisticsApi.get_binomial_pmf_svg((typeof n === "bigint" ? n : BigInt(Math.trunc(Number(n)))), p, width, height);
}

export function getPoissonPmfSvg(lambda: number, width: number, height: number): string {
    return getWasm().WasmStatisticsApi.get_poisson_pmf_svg(lambda, width, height);
}

export function getDescriptiveStats(data_csv: string): string {
    return getWasm().WasmStatisticsApi.get_descriptive_stats(data_csv);
}

export function runOneSampleTTest(data_csv: string, mu0: number, tail: string, alpha: number): string {
    return getWasm().WasmStatisticsApi.run_one_sample_t_test(data_csv, mu0, tail, alpha);
}

export function runTwoSampleTTest(x_csv: string, y_csv: string, pooled: boolean, tail: string, alpha: number): string {
    return getWasm().WasmStatisticsApi.run_two_sample_t_test(x_csv, y_csv, pooled, tail, alpha);
}

export function runOneWayAnova(groups_csv: string, tail: string): string {
    return getWasm().WasmStatisticsApi.run_one_way_anova(groups_csv, tail);
}

export function runChisqIndependence(table_csv: string, tail: string): string {
    return getWasm().WasmStatisticsApi.run_chisq_independence(table_csv, tail);
}

export function runChisqGof(obs_csv: string, exp_csv: string, tail: string): string {
    return getWasm().WasmStatisticsApi.run_chisq_gof(obs_csv, exp_csv, tail);
}

export function runFTest(x_csv: string, y_csv: string, tail: string, alpha: number): string {
    return getWasm().WasmStatisticsApi.run_f_test(x_csv, y_csv, tail, alpha);
}

export function runZTestProportion(successes: number | bigint, n: number | bigint, p0: number, tail: string, alpha: number): string {
    return getWasm().WasmStatisticsApi.run_z_test_proportion((typeof successes === "bigint" ? successes : BigInt(Math.trunc(Number(successes)))), (typeof n === "bigint" ? n : BigInt(Math.trunc(Number(n)))), p0, tail, alpha);
}

export function runZTestTwoProportions(x1: number | bigint, n1: number | bigint, x2: number | bigint, n2: number | bigint, tail: string): string {
    return getWasm().WasmStatisticsApi.run_z_test_two_proportions((typeof x1 === "bigint" ? x1 : BigInt(Math.trunc(Number(x1)))), (typeof n1 === "bigint" ? n1 : BigInt(Math.trunc(Number(n1)))), (typeof x2 === "bigint" ? x2 : BigInt(Math.trunc(Number(x2)))), (typeof n2 === "bigint" ? n2 : BigInt(Math.trunc(Number(n2)))), tail);
}

export function runPearsonCorrelation(x_csv: string, y_csv: string, tail: string, alpha: number): string {
    return getWasm().WasmStatisticsApi.run_pearson_correlation(x_csv, y_csv, tail, alpha);
}

export function runMannWhitneyU(x_csv: string, y_csv: string, tail: string, continuity: boolean): string {
    return getWasm().WasmStatisticsApi.run_mann_whitney_u(x_csv, y_csv, tail, continuity);
}

export function runKruskalWallis(groups_csv: string, tail: string): string {
    return getWasm().WasmStatisticsApi.run_kruskal_wallis(groups_csv, tail);
}

export function runWilcoxonSignedRank(x_csv: string, y_csv: string, tail: string, continuity: boolean): string {
    return getWasm().WasmStatisticsApi.run_wilcoxon_signed_rank(x_csv, y_csv, tail, continuity);
}

export function runSimpleLinearRegression(x_csv: string, y_csv: string): string {
    return getWasm().WasmStatisticsApi.run_simple_linear_regression(x_csv, y_csv);
}

export function runOlsSolveLinearSystem(a_matrix_csv: string, b_csv: string): string {
    return getWasm().WasmStatisticsApi.run_ols_solve_linear_system(a_matrix_csv, b_csv);
}

export function runRidgeRegression(x_matrix_csv: string, y_csv: string, alpha: number): string {
    return getWasm().WasmStatisticsApi.run_ridge_regression(x_matrix_csv, y_csv, alpha);
}

export function runLassoRegression(x_matrix_csv: string, y_csv: string, alpha: number, max_iter: number, tol: number): string {
    return getWasm().WasmStatisticsApi.run_lasso_regression(x_matrix_csv, y_csv, alpha, max_iter, tol);
}

export function runLogisticRegression(x_matrix_csv: string, y_csv: string, alpha: number, max_iter: number): string {
    return getWasm().WasmStatisticsApi.run_logistic_regression(x_matrix_csv, y_csv, alpha, max_iter);
}

export function logisticPredictProba(coefficients_csv: string, x_csv: string): number {
    return getWasm().WasmStatisticsApi.logistic_predict_proba(coefficients_csv, x_csv);
}

export function logisticPredict(coefficients_csv: string, x_csv: string): number {
    return getWasm().WasmStatisticsApi.logistic_predict(coefficients_csv, x_csv);
}

export function runKalmanFilterStep(state_csv: string, covariance_matrix_csv: string, f_matrix_csv: string, h_matrix_csv: string, q_matrix_csv: string, r_matrix_csv: string, observation_csv: string): string {
    return getWasm().WasmStatisticsApi.run_kalman_filter_step(state_csv, covariance_matrix_csv, f_matrix_csv, h_matrix_csv, q_matrix_csv, r_matrix_csv, observation_csv);
}

export function runKalmanFilter(initial_x_csv: string, initial_p_matrix_csv: string, f_matrix_csv: string, h_matrix_csv: string, q_matrix_csv: string, r_matrix_csv: string, observations_matrix_csv: string): string {
    return getWasm().WasmStatisticsApi.run_kalman_filter(initial_x_csv, initial_p_matrix_csv, f_matrix_csv, h_matrix_csv, q_matrix_csv, r_matrix_csv, observations_matrix_csv);
}

export function runGmmFit(data_matrix_csv: string, k: number, max_iter: number, tol: number): string {
    return getWasm().WasmStatisticsApi.run_gmm_fit(data_matrix_csv, k, max_iter, tol);
}

export function runGmmPdf(data_matrix_csv: string, x_csv: string, k: number, max_iter: number, tol: number): number {
    return getWasm().WasmStatisticsApi.run_gmm_pdf(data_matrix_csv, x_csv, k, max_iter, tol);
}

export function runGmmLogPdf(data_matrix_csv: string, x_csv: string, k: number, max_iter: number, tol: number): number {
    return getWasm().WasmStatisticsApi.run_gmm_log_pdf(data_matrix_csv, x_csv, k, max_iter, tol);
}

export function runGmmPredictProba(data_matrix_csv: string, x_csv: string, k: number, max_iter: number, tol: number): string {
    return getWasm().WasmStatisticsApi.run_gmm_predict_proba(data_matrix_csv, x_csv, k, max_iter, tol);
}

export function runGmmPredict(data_matrix_csv: string, x_csv: string, k: number, max_iter: number, tol: number): number {
    return getWasm().WasmStatisticsApi.run_gmm_predict(data_matrix_csv, x_csv, k, max_iter, tol);
}

export function runBayesianEstimation(y_csv: string, h_matrix_csv: string, prior_mean_csv: string, prior_cov_matrix_csv: string, noise_cov_matrix_csv: string): string {
    return getWasm().WasmStatisticsApi.run_bayesian_estimation(y_csv, h_matrix_csv, prior_mean_csv, prior_cov_matrix_csv, noise_cov_matrix_csv);
}

export function runBayesianEstimationWithPrecision(y_csv: string, h_matrix_csv: string, prior_mean_csv: string, prior_precision_matrix_csv: string, noise_cov_matrix_csv: string): string {
    return getWasm().WasmStatisticsApi.run_bayesian_estimation_with_precision(y_csv, h_matrix_csv, prior_mean_csv, prior_precision_matrix_csv, noise_cov_matrix_csv);
}

export function runBayesianEm(y_csv: string, h_matrix_csv: string, max_iter: number, tol: number): string {
    return getWasm().WasmStatisticsApi.run_bayesian_em(y_csv, h_matrix_csv, max_iter, tol);
}

export function evaluateExpression(expression: string, definitions: string): string {
    return getWasm().WasmStatisticsApi.evaluate_expression(expression, definitions);
}

