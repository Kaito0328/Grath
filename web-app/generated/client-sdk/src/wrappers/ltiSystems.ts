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

export function discreteResponse(expression: string, definitions: string, period: number, omega: Float64Array, count: number): string {
    return getWasm().WasmLtiSystemsApi.discrete_response(expression, definitions, period, omega, count);
}

export function stabilityMargins(expression: string, definitions: string, low: number, high: number): string {
    return getWasm().WasmLtiSystemsApi.stability_margins(expression, definitions, low, high);
}

export function timeResponse(expression: string, definitions: string, duration: number, count: number): Float64Array {
    return getWasm().WasmLtiSystemsApi.time_response(expression, definitions, duration, count);
}

export function poleZeroMap(expression: string, definitions: string): Float64Array {
    return getWasm().WasmLtiSystemsApi.pole_zero_map(expression, definitions);
}

export function evaluateTransferExpression(expression: string, definitions: string): string {
    return getWasm().WasmLtiSystemsApi.evaluate_transfer_expression(expression, definitions);
}

export function frequencyResponse(expression: string, definitions: string, omega: Float64Array): Float64Array {
    return getWasm().WasmLtiSystemsApi.frequency_response(expression, definitions, omega);
}

