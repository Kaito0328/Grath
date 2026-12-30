import { verify } from "../services/verifyMatrix";
import { useState, useEffect, useRef } from "react";
import { AppErrorCodes, tryParseAppErrorMessage } from "@my-project/client-sdk/api/runtime";
import type { LinalgCoeffType, LinalgOpMode, LinalgGroupKey } from "../LinalgOperations";
import { ensureClientSdkReady } from "../../../shared/wasm/ensureClientSdkReady";
import type { ResultItem } from "../model/solverResults";
import { solveMatrix, toCsv } from "../services/solveMatrix";

const errorMessage = (error: unknown): string => {
    if (error instanceof Error) return error.message;
    return typeof error === "string" ? error : "";
};

export function useMatrixSolver(mode: LinalgOpMode, coeffType: LinalgCoeffType, group: LinalgGroupKey) {
    const [rowsA, setRowsA] = useState(2);
    const [colsA, setColsA] = useState(2);
    const [dataA, setDataA] = useState<string[][]>([["1", "0"], ["0", "1"]]);

    const [rowsB, setRowsB] = useState(2);
    const [colsB, setColsB] = useState(2);
    const [dataB, setDataB] = useState<string[][]>([["1", "0"], ["0", "1"]]);

    const [loading, setLoading] = useState(false);
    const [result, setResult] = useState<ResultItem[] | null>(null);
    const [error, setError] = useState<string | null>(null);
    const [warning, setWarning] = useState<string | null>(null);
    const [numericUnaryMethod, setNumericUnaryMethod] = useState<"numeric" | "exact">("numeric");
    const [verificationLatex, setVerificationLatex] = useState<string | null>(null);
    const [verificationItems, setVerificationItems] = useState<ResultItem[]>([]);

    const canSelectNumericMethod =
        group === "unary" &&
        coeffType === "numeric" &&
        (mode === "eigenvalues" || mode === "svd");

    const revision = useRef<symbol | null>(null);

    useEffect(() => {
        setResult(null);
        setVerificationLatex(null);
        setVerificationItems([]);
        setError(null);
        setWarning(null);
        setLoading(false);
        return () => { revision.current = null; };
    }, [mode, group, coeffType, numericUnaryMethod, dataA, dataB]);

    useEffect(() => {
        setNumericUnaryMethod("numeric");
    }, [mode, group, coeffType]);

    const toUserMessageFromAppError = (rawMessage: string) => {
        const appErr = tryParseAppErrorMessage(rawMessage);
        if (appErr?.code === AppErrorCodes.LinalgExactSizeLimit) {
            if (mode === "eigenvalues") {
                if (coeffType === "rational") {
                    return "厳密固有値は 4×4 まで対応です。サイズを 4 以下にするか、数値モードで計算してください（有理数→数値への変換も可能です）。";
                }
                return "厳密固有値は 4×4 まで対応です。サイズを 4 以下にするか、数値モードで入力してください。";
            }
            if (mode === "svd") {
                if (coeffType === "rational") {
                    return "厳密 SVD は列数 4 以下まで対応です。列数を 4 以下にするか、数値モードで計算してください（有理数→数値への変換も可能です）。";
                }
                return "厳密 SVD は列数 4 以下まで対応です。列数を 4 以下にするか、数値モードで入力してください。";
            }
        }

        return appErr?.message || String(rawMessage || "エラーが発生しました。");
    };

    const handleResizeA = (r: number, c: number) => {
        setRowsA(r); setColsA(c);
        setDataA(prev => Array.from({ length: r }, (_, i) =>
            Array.from({ length: c }, (_, j) => prev[i]?.[j] || "0")
        ));
    };

    const handleResizeB = (r: number, c: number) => {
        setRowsB(r); setColsB(c);
        setDataB(prev => Array.from({ length: r }, (_, i) =>
            Array.from({ length: c }, (_, j) => prev[i]?.[j] || "0")
        ));
    };

    const updateCellA = (r: number, c: number, v: string) => {
        const newData = [...dataA];
        newData[r] = [...(newData[r] || [])];
        newData[r][c] = v;
        setDataA(newData);
    };

    const updateCellB = (r: number, c: number, v: string) => {
        const newData = [...dataB];
        newData[r] = [...(newData[r] || [])];
        newData[r][c] = v;
        setDataB(newData);
    };

    const onRun = async () => {
        const current = Symbol();
        revision.current = current;
        setLoading(true);
        setError(null);
        setWarning(null);
        setResult(null);
        setVerificationItems([]);
        setVerificationLatex(null);
        try {
            await ensureClientSdkReady();
            if (current !== revision.current) return;
            const exact = canSelectNumericMethod && numericUnaryMethod === "exact";
            const { items, warning } = await solveMatrix(mode, coeffType, dataA, dataB, exact);
            if (current !== revision.current) return;
            setResult(items);
            setWarning(warning ?? null);
            if (coeffType === "symbolic") {
                const verification = await verify(mode, items, toCsv(dataA));
                if (verification && current === revision.current) {
                    setVerificationItems(verification.items);
                    setVerificationLatex(verification.latex);
                }
            }
        } catch (e: unknown) {
            if (current === revision.current) setError(toUserMessageFromAppError(errorMessage(e)));
        } finally {
            if (current === revision.current) setLoading(false);
        }
    };

    return {
        rowsA, colsA, dataA, rowsB, colsB, dataB, updateCellA, updateCellB,
        handleResizeA, handleResizeB, canSelectNumericMethod, numericUnaryMethod,
        setNumericUnaryMethod, onRun, loading, result, warning, error,
        verificationItems, verificationLatex,
    };
}
