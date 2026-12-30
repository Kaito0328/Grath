import { beforeAll, describe, expect, it } from "vitest";
import * as wasm from "wasm-lib";
import { bindWasmFromWasmLib, RationalMatrixDto } from "@my-project/client-sdk";
import { rationalMatrixDtoFromCells } from "../../features/linalg/model/rationalMatrixDto";

beforeAll(() => bindWasmFromWasmLib(wasm));

function matrix(cells: string[][]) {
    const dto = rationalMatrixDtoFromCells(cells);
    if (!dto) throw new Error("Invalid matrix fixture");
    return RationalMatrixDto.fromDto(dto);
}

describe("有理数行列の SDK と WASM の契約", () => {
    it("非正方行列を二度転置しても約分済みの値と形を保つ", () => {
        const input = matrix([["6/-8", "0.125", "0"], ["1", "-2", "3"]]);
        const before = structuredClone(input.toDto());
        const transposed = input.transpose();
        expect(transposed.rows()).toBe(3);
        expect(transposed.toDto().values[0][0]).toEqual({ numer: -3, denom: 4 });
        expect(transposed.transpose().toDto()).toEqual(before);
        expect(input.toDto()).toEqual(before);
    });

    it("行列と逆行列の積が厳密に単位行列になる", () => {
        const identity = matrix([["1", "0"], ["0", "1"]]).toDto();
        for (let n = -5; n <= 5; n++) {
            // 行列式は常に -1
            const a = matrix([[String(n), String(n + 1)], [String(n + 1), String(n + 2)]]);
            expect(a.mul(a.inverse()).toDto()).toEqual(identity);
        }
    });

    it("特異行列の逆行列と不一致な次元の積を拒否する", () => {
        const singular = matrix([["1", "2"], ["2", "4"]]);
        expect(() => singular.inverse()).toThrow();
        expect(() => singular.mul(matrix([["1"]]))).toThrow();
    });
});
