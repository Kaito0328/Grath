// @ts-nocheck
export async function initWasm(args?: unknown) {
	const wasm = (await import("wasm-lib")) as unknown as Record<string, unknown>;
	const maybeInit = wasm["default"];
	if (typeof maybeInit === "function") {
		await (maybeInit as (a?: unknown) => Promise<unknown> | unknown)(args);
	}
	return wasm;
}

export default initWasm;

export * from "./api/concreteMath";
export * from "./api/statisticsApi";
// <inspector:wasm-bindings>
// </inspector:wasm-bindings>

export function bindWasmFromWasmLib(wasmLib: unknown) {
	// <inspector:wasm-bind-calls>
	// </inspector:wasm-bind-calls>
}

// <inspector:type-api-exports>
// </inspector:type-api-exports>

// <inspector:generated-api-exports>
// </inspector:generated-api-exports>
export { PolynomialSolverHelper } from "./api/polynomialSolver";
export { LinalgApi } from "./api/linalgApi";
export { FiniteFieldApi } from "./api/finiteFieldApi";
export { SourceCodingApi } from "./api/sourceCodingApi";
export type { SourceCodingCodec } from "./api/sourceCodingApi";
export { CodingApi } from "./api/codingApi";
export { SignalProcessingApi } from "./api/signalProcessingApi";

export { evaluateExpression as linalgExpression } from "./wrappers/linalg";
export { evaluateExpression as polynomialExpression } from "./wrappers/polynomial";
export { evaluateExpression as concreteMathExpression } from "./wrappers/concreteMath";
export { evaluateExpression as statisticsExpression } from "./wrappers/statistics";
export { evaluateExpression as signalProcessingExpression } from "./wrappers/signalProcessing";
export { evaluateExpression as finiteFieldExpression } from "./wrappers/finiteField";
export { evaluateTransferExpression as ltiSystemsExpression } from "./wrappers/ltiSystems";
export { runKalmanFilterStep } from "./wrappers/statistics";
export { pitchHz } from "./wrappers/signalProcessing";
export { trainEpoch, predictClasses } from "./wrappers/machineLearning";
export { frequencyResponse as ltiFrequencyResponse } from "./wrappers/ltiSystems";
export { timeResponse as ltiTimeResponse, poleZeroMap as ltiPoleZeroMap } from "./wrappers/ltiSystems";
export { stabilityMargins as ltiStabilityMargins } from "./wrappers/ltiSystems";
export { discreteResponse as ltiDiscreteResponse } from "./wrappers/ltiSystems";
