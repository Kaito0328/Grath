import { LinalgApi, RationalMatrixDto } from "@my-project/client-sdk";
import type { LinalgCoeffType, LinalgOpMode } from "../LinalgOperations";
import { rationalMatrixDtoFromCells, rationalMatrixDtoToCsv } from "../model/rationalMatrixDto";
import { legacyMatrixItems, type ResultItem } from "../model/solverResults";
import { decompose } from "./decomposition";

export const toCsv = (data: string[][]) =>
    data.map(row => row.map(c => c.trim() || "0").join(",")).join(";");

function validateNumeric(data: string[][]) {
    const decimal = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/;
    if (data.some(row => row.some(cell => !decimal.test(cell.trim() || "0") || !Number.isFinite(Number(cell))))) {
        throw new Error("数値計算モードですが、無効な数値が含まれています。");
    }
}

export async function solveMatrix(
    mode: LinalgOpMode, coeff: LinalgCoeffType, a: string[][], b: string[][], exact: boolean,
): Promise<{ items: ResultItem[]; warning?: string }> {
    if (coeff === "numeric") {
        validateNumeric(a);
        if (mode === "add" || mode === "mul") validateNumeric(b);
    }
    if (mode === "lu" || mode === "qr" || mode === "svd" || mode === "eigenvalues") {
        return decompose(mode, coeff, a, exact);
    }
    if (mode !== "inv" && mode !== "add" && mode !== "mul") throw new Error("未実装の演算です。");

    if (coeff === "rational") {
        const matrix = (cells: string[][]) => {
            const dto = rationalMatrixDtoFromCells(cells);
            if (!dto) throw new Error("有理数を DTO に変換できませんでした。整数、a/b、小数、または \\frac{a}{b} 形式で入力してください。");
            return RationalMatrixDto.fromDto(dto);
        };
        const left = matrix(a);
        const result = mode === "inv" ? left.inverse() : mode === "add" ? left.add(matrix(b)) : left.mul(matrix(b));
        return { items: legacyMatrixItems(rationalMatrixDtoToCsv(result.toDto()), mode) };
    }
    const numeric = coeff === "numeric";
    const operations = {
        inv: numeric ? LinalgApi.invNumeric : LinalgApi.invSymbolic,
        add: numeric ? LinalgApi.addNumeric : LinalgApi.addSymbolic,
        mul: numeric ? LinalgApi.mulNumeric : LinalgApi.mulSymbolic,
    };
    const result = await operations[mode](toCsv(a), toCsv(b));
    return { items: legacyMatrixItems(result, mode) };
}
