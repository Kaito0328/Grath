/* eslint-disable */
/* tslint:disable */
// --- Auto-generated TypeScript Wrapper (wasm class bindings) ---

export type MachineLearningModule = typeof import("wasm-lib");

let wasm: MachineLearningModule | null = null;

export function setWasm(module: MachineLearningModule) {
    wasm = module;
}

export function setWasmFromWasmLib(wasmLib: unknown) {
    setWasm(wasmLib as MachineLearningModule);
}

function getWasm(): MachineLearningModule {
    if (!wasm) {
        throw new Error("wasm module is not set for MachineLearning. Call setWasmFromWasmLib() after wasm initialization.");
    }
    return wasm;
}

export function predictClasses(weights: Float64Array, features: Float64Array, width: number, hidden: number, classes: number): Float64Array {
    return getWasm().WasmMachineLearningApi.predict_classes(weights, features, width, hidden, classes);
}

export function trainEpoch(weights: Float64Array, features: Float64Array, labels: Float64Array, width: number, hidden: number, classes: number, rate: number): Float64Array {
    return getWasm().WasmMachineLearningApi.train_epoch(weights, features, labels, width, hidden, classes, rate);
}

