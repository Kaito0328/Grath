/* eslint-disable */
/* tslint:disable */
// --- Auto-generated TypeScript Wrapper (wasm class bindings) ---

export type LtiSystemsModule = typeof import("wasm-lib");

let wasm: LtiSystemsModule | null = null;

export function setWasm(module: LtiSystemsModule) {
    wasm = module;
}

export function setWasmFromWasmLib(wasmLib: unknown) {
    setWasm(wasmLib as LtiSystemsModule);
}

function getWasm(): LtiSystemsModule {
    if (!wasm) {
        throw new Error("wasm module is not set for LtiSystems. Call setWasmFromWasmLib() after wasm initialization.");
    }
    return wasm;
}

export function evaluateTransferExpression(expression: string, definitions: string): string {
    return getWasm().WasmLtiSystemsApi.evaluate_transfer_expression(expression, definitions);
}

export function frequencyResponse(expression: string, definitions: string, omega: Float64Array): Float64Array {
    return getWasm().WasmLtiSystemsApi.frequency_response(expression, definitions, omega);
}

