/* eslint-disable */
/* tslint:disable */
// --- Auto-generated TypeScript Wrapper (wasm class bindings) ---

export type PolynomialModule = typeof import("wasm-lib");

let wasm: PolynomialModule | null = null;

export function setWasm(module: PolynomialModule) {
    wasm = module;
}

export function setWasmFromWasmLib(wasmLib: unknown) {
    setWasm(wasmLib as PolynomialModule);
}

function getWasm(): PolynomialModule {
    if (!wasm) {
        throw new Error("wasm module is not set for Polynomial. Call setWasmFromWasmLib() after wasm initialization.");
    }
    return wasm;
}

export type ExactPolynomialValueDto =
  {
    coefficients: string[];
  };

export type FormattedRootDto =
  {
    latex: string;
    text: string;
  };

export type PolynomialRootsDto =
  {
    roots: FormattedRootDto[];
  };

type TypeApiWasmBindings = {
    exact_polynomial_solve(value: unknown): PolynomialRootsDto;
};

function getTypeApiWasm(): PolynomialModule & TypeApiWasmBindings {
    return getWasm() as PolynomialModule & TypeApiWasmBindings;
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

export class ExactPolynomial {
    private constructor(private readonly raw: ExactPolynomialValueDto) {}

    static fromDto(value: ExactPolynomialValueDto): ExactPolynomial {
        return new ExactPolynomial(value);
    }

    toDto(): ExactPolynomialValueDto {
        return this.raw;
    }

    solve(): PolynomialRootsDto {
        return normalizeDtoValue(getTypeApiWasm().exact_polynomial_solve(this.raw));
    }

}

export function solveRational(coeffs: string): string {
    return getWasm().WasmPolynomialApi.solve_rational(coeffs);
}

export function evaluateExpression(expression: string, definitions: string): string {
    return getWasm().WasmPolynomialApi.evaluate_expression(expression, definitions);
}

export function findRootsSymbolicExpr(coeffs: string): string {
    return getWasm().WasmPolynomialApi.find_roots_symbolic_expr(coeffs);
}

