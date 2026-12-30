import {
    ExactMatrix, NumericMatrix,
    type ExactLuDto, type NumericLuDto,
    type ExactQrDto, type NumericQrDto,
    type ExactSvdDto, type NumericSvdDto,
    type ExactEigenDto, type NumericEigenDto,
} from "@my-project/client-sdk";
import type { LinalgCoeffType } from "../LinalgOperations";
import type { ResultItem } from "../model/solverResults";
import { numericTokenToRational } from "../model/rationalMatrixDto";

type Mode = "lu" | "qr" | "svd" | "eigenvalues";
type Cell = number | string;

const parseRationalLikeToNumber = (raw: string): number | null => {
    const t = (raw ?? "").trim();
    if (!t) return 0;

    // plain number
    if (/^-?\d+(?:\.\d+)?$/.test(t)) {
        const n = Number(t);
        return Number.isFinite(n) ? n : null;
    }

    // a/b
    const frac = t.match(/^(-?\d+)\s*\/\s*(-?\d+)$/);
    if (frac) {
        const n = Number(frac[1]);
        const d = Number(frac[2]);
        if (!Number.isFinite(n) || !Number.isFinite(d) || d === 0) return null;
        return n / d;
    }

    // \frac{a}{b} (optionally with a leading '-')
    const latexFrac = t.match(/^(-?)\\frac\{(-?\d+)\}\{(-?\d+)\}$/);
    if (latexFrac) {
        let n = Number(latexFrac[2]);
        const d = Number(latexFrac[3]);
        if (latexFrac[1] === "-") n = -n;
        if (!Number.isFinite(n) || !Number.isFinite(d) || d === 0) return null;
        return n / d;
    }

    return null;
};

function factor(name: string, rows: Cell[][]): ResultItem {
    const body = rows.map(row => row.join(" & ")).join(" \\\\ ");
    return {
        label: `$${name}$`,
        value: rows.map(row => row.join(",")).join(";"),
        latex: `${name} = \\begin{pmatrix} ${body} \\end{pmatrix}`,
    };
}

function eigenItems(values: Cell[], vectors: number[][] = []): ResultItem[] {
    const items: ResultItem[] = values.map((v, i) => {
        const name = `\\lambda_{${i + 1}}`;
        return { label: `$${name}$`, value: String(v), latex: `${name} = ${v}` };
    });
    vectors[0]?.forEach((_, j) => {
        const column = vectors.map(row => [row[j]]);
        items.push({ ...factor(`v_{${j + 1}}`, column), kind: "linalg.vector" });
    });
    return items;
}

type Factorization =
    | ExactLuDto | NumericLuDto | ExactQrDto | NumericQrDto
    | ExactSvdDto | NumericSvdDto | ExactEigenDto | NumericEigenDto;

function toItems(result: Factorization) {
    if ("lower" in result) return [factor("L", result.lower), factor("U", result.upper)];
    if ("q" in result) return [factor("Q", result.q), factor("R", result.r)];
    if ("u" in result) return [factor("U", result.u), factor("S", result.s), factor("V", result.v)];
    return eigenItems(result.values, "vectors" in result ? result.vectors : undefined);
}

function numeric(mode: Mode, values: number[][]) {
    const matrix = NumericMatrix.fromDto({ values });
    return toItems(mode === "eigenvalues" ? matrix.eigen() : matrix[mode]());
}

function exact(mode: Mode, values: string[][], symbolic: boolean) {
    const matrix = ExactMatrix.fromDto({ values });
    switch (mode) {
        case "lu":
            return toItems(symbolic ? matrix.luSymbolic() : matrix.luRational());
        case "qr":
            if (!symbolic) throw new Error("有理数の QR 分解は未対応です。数値または記号モードで計算してください。");
            return toItems(matrix.qrSymbolic());
        case "svd":
            if (!symbolic) throw new Error("有理数の SVD は未対応です。数値または記号モードで計算してください。");
            return toItems(matrix.svdSymbolic());
        case "eigenvalues":
            if (symbolic) throw new Error("記号行列の固有値は未対応です。数値または有理数モードで計算してください。");
            return toItems(matrix.eigenvaluesRational());
    }
}

export function decompose(mode: Mode, coeff: LinalgCoeffType, cells: string[][], exactNumeric: boolean) {
    if (coeff === "numeric" && !exactNumeric) {
        return { items: numeric(mode, cells.map(row => row.map(Number))) };
    }
    const cols = cells[0]?.length;
    if (mode === "eigenvalues" && cells.length !== cols) {
        throw new Error("固有値は正方行列（行=列）のみ対応です。");
    }
    // 厳密 SVD では A^H A の列数が固有値問題の次数になる。
    if ((mode === "eigenvalues" || mode === "svd") && cols > 4) {
        const limit = mode === "svd" ? "厳密 SVD は列数 4 以下" : "厳密固有値は 4×4 以下";
        if (coeff === "symbolic") throw new Error(`${limit}まで対応です。`);
        const values = cells.map(row => row.map(cell => {
            const n = parseRationalLikeToNumber(cell);
            if (n === null) throw new Error("有理数を小数に変換できませんでした。");
            return n;
        }));
        return { items: numeric(mode, values), warning: `${limit}のため、数値計算を実行しました。` };
    }
    const values = cells.map(row => row.map(cell => {
        if (!exactNumeric) return cell.trim() || "0";
        const fraction = numericTokenToRational(cell);
        if (!fraction) throw new Error("厳密計算に変換できない値があります。数値のみ入力してください。");
        return fraction;
    }));
    return { items: exact(mode, values, coeff === "symbolic") };
}
