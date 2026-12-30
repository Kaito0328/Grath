import * as W from "../wrappers/statistics";
import { withReady } from "./runtime";

export type DescriptiveStats = Record<keyof W.DescriptiveStatsDto, number>;
export type TestResult = Pick<W.TestResultDto, "stat" | "p_value" | "method"> &
    Partial<Omit<W.TestResultDto, "stat" | "p_value" | "method" | "n1" | "n2">> &
    { n1?: number; n2?: number };
export type RegressionResultDTO = Omit<W.RegressionResultDto, "r_squared"> & {
    rSquared: number;
    r_squared?: number;
};

export class RegressionResult {
    private readonly _dto: RegressionResultDTO;

    constructor(dto: RegressionResultDTO) {
        this._dto = dto;
    }

    toDTO(): RegressionResultDTO {
        return this._dto;
    }

    get intercept(): number {
        return Number(this._dto.intercept);
    }

    get slope(): number {
        return Number(this._dto.slope);
    }

    get rSquared(): number {
        const v = this._dto.r_squared ?? this._dto.rSquared;
        return Number(v);
    }

    get coefficients(): number[] {
        return Array.isArray(this._dto.coefficients) ? this._dto.coefficients.map(Number) : [];
    }

    get residuals(): number[] {
        return Array.isArray(this._dto.residuals) ? this._dto.residuals.map(Number) : [];
    }
}

function parseJson<T>(raw: string): T {
    return JSON.parse(raw) as T;
}

function asArray(data: Float64Array | number[]): number[] {
    return Array.isArray(data) ? data : Array.from(data);
}

function toCsv(data: Float64Array | number[]): string {
    return asArray(data).join(",");
}

function optionalNumber(value: number | string) {
    const n = Number(value);
    return Number.isFinite(n) ? n : undefined;
}

function normalizeTestResult(raw: W.TestResultDto): TestResult {
    return {
        ...raw,
        df1: optionalNumber(raw.df1),
        df2: optionalNumber(raw.df2),
        ci_lower: optionalNumber(raw.ci_lower),
        ci_upper: optionalNumber(raw.ci_upper),
        effect: optionalNumber(raw.effect),
        n1: optionalNumber(raw.n1),
        n2: optionalNumber(raw.n2),
    };
}

function regressionResult(raw: W.RegressionResultDto): RegressionResult {
    return new RegressionResult({ ...raw, rSquared: raw.r_squared });
}

export class StatisticsApi {
    static async getDescriptiveStats(data: Float64Array | number[]): Promise<DescriptiveStats> {
        return withReady(() => {
            const stats = W.StatSample.fromDto({ data: asArray(data) }).describe();
            return { ...stats, n: Number(stats.n) };
        });
    }

    static async runOneSampleTTest(
        data: Float64Array | number[],
        mu0: number,
        tail = "two-sided",
        alpha = 0.05,
    ): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.StatSample.fromDto({ data: asArray(data) }).oneSampleTTest(mu0, tail, alpha)));
    }

    static async runTwoSampleTTest(
        x: Float64Array | number[],
        y: Float64Array | number[],
        pooled: boolean,
        tail = "two-sided",
        alpha = 0.05,
    ): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.SamplePair.fromDto({ x: asArray(x), y: asArray(y) }).twoSampleTTest(pooled, tail, alpha)));
    }

    static async runOneWayAnova(groups: number[][], tail = "greater"): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.SampleGroups.fromDto({ groups }).oneWayAnova(tail)));
    }

    static async runChisqIndependence(table: number[][], tail = "greater"): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.CountTable.fromDto({ table: table.map(row => row.map(Math.trunc)) }).chisqIndependence(tail)));
    }

    static async runChisqGof(
        observed: Float64Array | number[],
        expected: Float64Array | number[],
        tail = "greater",
    ): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.GoodnessOfFit.fromDto({ obs: asArray(observed), exp: asArray(expected) }).chisqGof(tail)));
    }

    static async runFTest(
        x: Float64Array | number[],
        y: Float64Array | number[],
        tail = "two-sided",
        alpha = 0.05,
    ): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.SamplePair.fromDto({ x: asArray(x), y: asArray(y) }).fTest(tail, alpha)));
    }

    static async runPearsonCorrelation(
        x: Float64Array | number[],
        y: Float64Array | number[],
        tail = "two-sided",
        alpha = 0.05,
    ): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.SamplePair.fromDto({ x: asArray(x), y: asArray(y) }).pearsonCorrelation(tail, alpha)));
    }

    static async runMannWhitneyU(
        x: Float64Array | number[],
        y: Float64Array | number[],
        tail = "two-sided",
        continuity = true,
    ): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.SamplePair.fromDto({ x: asArray(x), y: asArray(y) }).mannWhitneyU(tail, continuity)));
    }

    static async runKruskalWallis(groups: number[][], tail = "two-sided"): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.SampleGroups.fromDto({ groups }).kruskalWallis(tail)));
    }

    static async runWilcoxonSignedRank(
        x: Float64Array | number[],
        y: Float64Array | number[],
        tail = "two-sided",
        continuity = true,
    ): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.SamplePair.fromDto({ x: asArray(x), y: asArray(y) }).wilcoxonSignedRank(tail, continuity)));
    }

    static async runSimpleLinearRegression(
        x: Float64Array | number[],
        y: Float64Array | number[],
    ): Promise<RegressionResult> {
        return withReady(() => regressionResult(W.SamplePair.fromDto({ x: asArray(x), y: asArray(y) }).simpleLinearRegression()));
    }

    static async runZTestProportion(
        successes: number,
        n: number,
        p0: number,
        tail = "two-sided",
        alpha = 0.05,
    ): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.Proportion.fromDto({ successes, n }).zTestProportion(p0, tail, alpha)));
    }

    static async runZTestTwoProportions(
        x1: number,
        n1: number,
        x2: number,
        n2: number,
        tail = "two-sided",
    ): Promise<TestResult> {
        return withReady(() => normalizeTestResult(W.ProportionPair.fromDto({ x1, n1, x2, n2 }).zTestTwoProportions(tail)));
    }

    static async sampleNormal(mean: number, std: number, n: number): Promise<number[]> {
        return await withReady(() => parseJson<number[]>(W.sampleNormal(mean, std, n)));
    }

    static async sampleT(df: number, n: number): Promise<number[]> {
        return await withReady(() => parseJson<number[]>(W.sampleT(df, n)));
    }

    static async sampleChisq(df: number, n: number): Promise<number[]> {
        return await withReady(() => parseJson<number[]>(W.sampleChisq(df, n)));
    }

    static async sampleF(df1: number, df2: number, n: number): Promise<number[]> {
        return await withReady(() => parseJson<number[]>(W.sampleF(df1, df2, n)));
    }

    static async sampleBinomial(nTrials: number, p: number, nSamples: number): Promise<number[]> {
        return await withReady(() => {
            return parseJson<number[]>(W.sampleBinomial(nTrials, p, nSamples));
        });
    }

    static async samplePoisson(lambda: number, n: number): Promise<number[]> {
        return await withReady(() => parseJson<number[]>(W.samplePoisson(lambda, n)));
    }

    static async addGaussianNoise(data: Float64Array | number[], std: number): Promise<number[]> {
        return await withReady(() => parseJson<number[]>(W.addGaussianNoise(toCsv(data), std)));
    }

    static async addOutliers(
        data: Float64Array | number[],
        count: number,
        minVal: number,
        maxVal: number,
    ): Promise<number[]> {
        return await withReady(() =>
            parseJson<number[]>(W.addOutliers(toCsv(data), count, minVal, maxVal)),
        );
    }

    static async getNormalPdfSvg(mean: number, std: number, width = 640, height = 320): Promise<string> {
        return await withReady(() => W.getNormalPdfSvg(mean, std, width, height));
    }

    static async getTPdfSvg(df: number, width = 640, height = 320): Promise<string> {
        return await withReady(() => W.getTPdfSvg(df, width, height));
    }

    static async getChisqPdfSvg(df: number, width = 640, height = 320): Promise<string> {
        return await withReady(() => W.getChisqPdfSvg(df, width, height));
    }

    static async getFPdfSvg(df1: number, df2: number, width = 640, height = 320): Promise<string> {
        return await withReady(() => W.getFPdfSvg(df1, df2, width, height));
    }

    static async getBinomialPmfSvg(n: number, p: number, width = 640, height = 320): Promise<string> {
        return await withReady(() => {
            return W.getBinomialPmfSvg(n, p, width, height);
        });
    }

    static async getPoissonPmfSvg(lambda: number, width = 640, height = 320): Promise<string> {
        return await withReady(() => W.getPoissonPmfSvg(lambda, width, height));
    }
}
