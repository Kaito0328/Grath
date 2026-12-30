import { beforeAll, describe, expect, it } from "vitest";
import * as wasm from "wasm-lib";
import { bindWasmFromWasmLib, ExactMatrix, LinalgApi, NumericMatrix } from "@my-project/client-sdk";
import { solveMatrix } from "../../features/linalg/services/solveMatrix";
import { verify } from "../../features/linalg/services/verifyMatrix";

beforeAll(() => bindWasmFromWasmLib(wasm));

const transpose = (a: number[][]) => a[0].map((_, j) => a.map(row => row[j]));
const multiply = (a: number[][], b: number[][]) => a.map(row =>
    transpose(b).map(column => row.reduce((sum, v, i) => sum + v * column[i], 0))
);
function expectMatrix(actual: number[][], expected: number[][]) {
    expect(actual.length).toBe(expected.length);
    expected.forEach((row, i) => {
        expect(actual[i].length).toBe(row.length);
        row.forEach((v, j) => expect(actual[i][j]).toBeCloseTo(v, 8));
    });
}

describe("行列分解の SDK と画面の契約", () => {
    it("LU の順序とコピー用の値は従来 API と一致する", async () => {
        const { items } = await solveMatrix("lu", "numeric", [["2", "1"], ["1", "3"]], [], false);
        expect(items.map(item => item.label)).toEqual(["$L$", "$U$"]);
        expect(items.map(item => item.value).join("|")).toBe(await LinalgApi.luNumeric("2,1;1,3"));
    });

    it("縦長・横長の行列を QR と U S V^T から復元できる", () => {
        const input = [[3, 1], [1, 4], [2, 1]];
        for (const values of [input, transpose(input)]) {
            const matrix = NumericMatrix.fromDto({ values });
            const { q, r } = matrix.qr();
            expectMatrix(multiply(q, r), values);
            const { u, s, v } = matrix.svd();
            expectMatrix(multiply(multiply(u, s), transpose(v)), values);
        }
    });

    it("固有ベクトルの各列と固有値の対応を維持する", async () => {
        const { items } = await solveMatrix("eigenvalues", "numeric", [["2", "1"], ["1", "2"]], [], false);
        expect(items).toHaveLength(4);
        for (let i = 0; i < 2; i++) {
            const lambda = Number(items[i].value);
            const vector = items[i + 2];
            expect(vector.kind).toBe("linalg.vector");
            const [x, y] = vector.value.split(";").map(Number);
            expect(Math.hypot(x, y)).toBeGreaterThan(0);
            expect(2 * x + y).toBeCloseTo(lambda * x);
            expect(x + 2 * y).toBeCloseTo(lambda * y);
        }
    });

    it("有理数を丸めずに表示し、記号の LU を検算できる", async () => {
        const { items } = await solveMatrix("lu", "rational", [["3", "0"], ["1", "2"]], [], false);
        expect(items[0].value).toBe("1,0;1/3,1");
        const symbolic = await solveMatrix("lu", "symbolic", [["1", "x"], ["0", "1"]], [], false);
        const check = await verify("lu", symbolic.items, "1,x;0,1");
        expect(check?.items[1].value).toBe("1,x;0,1");
        const exact = await solveMatrix("eigenvalues", "numeric", [["0.125"]], [], true);
        expect(exact.items[0].value).toBe("1/8");
    });

    it("サイズ上限を超えた有理数の SVD は警告付きで数値計算に移る", async () => {
        const input = [["1/2", "0", "0", "0", "0"]];
        const result = await solveMatrix("svd", "rational", input, [], false);
        expect(result.warning).toContain("数値計算");
        expect(result.items.map(item => item.label)).toEqual(["$U$", "$S$", "$V$"]);
        await expect(solveMatrix("svd", "symbolic", input, [], false)).rejects.toThrow("列数");
    });

    it("空、非矩形、非有限値、特異行列と不正な式を拒否する", () => {
        for (const values of [[], [[]], [[1, 2], [1]], [[Infinity]], [[NaN]], [[1, 2], [2, 4]]]) {
            expect(() => NumericMatrix.fromDto({ values }).lu()).toThrow();
        }
        expect(() => ExactMatrix.fromDto({ values: [["?"]] }).luRational()).toThrow();
    });
});
