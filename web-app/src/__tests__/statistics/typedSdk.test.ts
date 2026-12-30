import { beforeAll, describe, expect, it } from "vitest";
import {
  ExactPolynomial, PolynomialSolverHelper, RegressionData, StatisticsApi,
} from "@my-project/client-sdk";
import { advanceKalman } from "../../features/statistics/services/kalman";
import { ensureClientSdkReady } from "../../shared/wasm/ensureClientSdkReady";

beforeAll(ensureClientSdkReady);

describe("型付き SDK と既存の画面からの呼び出し", () => {
  it("分数係数と重複した解の表示を保持する", async () => {
    const coefficients = ["1/2", "-1", "1/2"];
    const { roots } = ExactPolynomial.fromDto({ coefficients }).solve();
    expect(roots.map(root => root.text)).toEqual(["1", "1"]);
    expect(await PolynomialSolverHelper.solveRationalFormatted(coefficients.join(","))).toEqual(roots);
  });

  it("検定の未定義な自由度を省略し、整数の分割表を渡せる", async () => {
    const test = await StatisticsApi.runChisqIndependence([[10, 10], [10, 10]]);
    expect(test.df1).toBe(1);
    expect(test.df2).toBeUndefined();
    expect(test.p_value).toBeCloseTo(1);
    expect((await StatisticsApi.runZTestProportion(50, 100, 0.5)).stat).toBe(0);
  });

  it("回帰の決定係数の両表記を保持する", async () => {
    const fit = await StatisticsApi.runSimpleLinearRegression(new Float64Array([1, 2, 3]), [2, 4, 6]);
    expect(fit.rSquared).toBeCloseTo(1);
    expect(fit.toDTO().r_squared).toBe(fit.rSquared);
  });

  it("不揃いな行列を計算前に拒否する", () => {
    const data = RegressionData.fromDto({ x: [[1, 2], [3]], y: [1, 2] });
    expect(() => data.ridgeRegression(0.1)).toThrow(/STATISTICS_INVALID_PARAMETER/);
  });

  it("途中から再開しても一括実行と一致し、過去の状態を変更しない", async () => {
    const inputs = ["0", "1", "1", "1", "0", "1", "2;3;4"];
    const first = await advanceKalman(inputs, [], false);
    const resumed = await advanceKalman(inputs, first, true);
    expect(first).toHaveLength(1);
    expect(first[0].filtered_state).toEqual([1]);
    expect(resumed).toEqual(await advanceKalman(inputs, [], true));
  });
});

describe("検定の型付き SDK と従来の文字列 API の互換性", () => {
  const x = [1, 4, 2, 5, 8];
  const y = [3, 2, 7, 6, 9];
  const a = x.join(",");
  const b = y.join(",");
  const groups = a + ";" + b;
  const tail = "two-sided";
  const api = StatisticsApi;

  it("対応の有無、片側指定、連続性補正を含む検定結果が一致する", async () => {
    const { WasmStatisticsApi: old } = await import("wasm-lib");
    const cases = [
      [api.runOneSampleTTest(x, 3), old.run_one_sample_t_test(a, 3, tail, 0.05)],
      [api.runTwoSampleTTest(x, y, false), old.run_two_sample_t_test(a, b, false, tail, 0.05)],
      [api.runTwoSampleTTest(x, y, true, "less"), old.run_two_sample_t_test(a, b, true, "less", 0.05)],
      [api.runOneWayAnova([x, y]), old.run_one_way_anova(groups, "greater")],
      [api.runFTest(x, y), old.run_f_test(a, b, tail, 0.05)],
      [api.runChisqGof([6, 4], [5, 5]), old.run_chisq_gof("6,4", "5,5", "greater")],
      [api.runChisqIndependence([x, y]), old.run_chisq_independence(groups, "greater")],
      [api.runPearsonCorrelation(x, y), old.run_pearson_correlation(a, b, tail, 0.05)],
      [api.runMannWhitneyU(x, y), old.run_mann_whitney_u(a, b, tail, true)],
      [api.runKruskalWallis([x, y]), old.run_kruskal_wallis(groups, tail)],
      [api.runWilcoxonSignedRank(x, y, tail, false), old.run_wilcoxon_signed_rank(a, b, tail, false)],
      [api.runZTestProportion(22, 50, 0.5), old.run_z_test_proportion(BigInt(22), BigInt(50), 0.5, tail, 0.05)],
      [api.runZTestTwoProportions(22, 50, 33, 50),
        old.run_z_test_two_proportions(BigInt(22), BigInt(50), BigInt(33), BigInt(50), tail)],
    ] as const;
    for (const [result, json] of cases) {
      const expected = JSON.parse(json, (_, value) => value ?? undefined);
      expect(await result, expected.method).toEqual(expected);
    }
  });
});
