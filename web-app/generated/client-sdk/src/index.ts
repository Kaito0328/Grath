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
export { setWasmFromWasmLib as setAlgebraicWasm } from "./wrappers/algebraic";
export { setWasmFromWasmLib as setCodingWasm } from "./wrappers/coding";
export { setWasmFromWasmLib as setCommonWasm } from "./wrappers/common";
export { setWasmFromWasmLib as setConcreteMathWasm } from "./wrappers/concreteMath";
export { setWasmFromWasmLib as setFiniteFieldWasm } from "./wrappers/finiteField";
export { setWasmFromWasmLib as setLinalgWasm } from "./wrappers/linalg";
export { setWasmFromWasmLib as setLtiSystemsWasm } from "./wrappers/ltiSystems";
export { setWasmFromWasmLib as setMachineLearningWasm } from "./wrappers/machineLearning";
export { setWasmFromWasmLib as setPolynomialWasm } from "./wrappers/polynomial";
export { setWasmFromWasmLib as setSignalProcessingWasm } from "./wrappers/signalProcessing";
export { setWasmFromWasmLib as setSourceCodingWasm } from "./wrappers/sourceCoding";
export { setWasmFromWasmLib as setStatisticsWasm } from "./wrappers/statistics";

import { setWasmFromWasmLib as setAlgebraicWasmFromWasmLib } from "./wrappers/algebraic";
import { setWasmFromWasmLib as setCodingWasmFromWasmLib } from "./wrappers/coding";
import { setWasmFromWasmLib as setCommonWasmFromWasmLib } from "./wrappers/common";
import { setWasmFromWasmLib as setConcreteMathWasmFromWasmLib } from "./wrappers/concreteMath";
import { setWasmFromWasmLib as setFiniteFieldWasmFromWasmLib } from "./wrappers/finiteField";
import { setWasmFromWasmLib as setLinalgWasmFromWasmLib } from "./wrappers/linalg";
import { setWasmFromWasmLib as setLtiSystemsWasmFromWasmLib } from "./wrappers/ltiSystems";
import { setWasmFromWasmLib as setMachineLearningWasmFromWasmLib } from "./wrappers/machineLearning";
import { setWasmFromWasmLib as setPolynomialWasmFromWasmLib } from "./wrappers/polynomial";
import { setWasmFromWasmLib as setSignalProcessingWasmFromWasmLib } from "./wrappers/signalProcessing";
import { setWasmFromWasmLib as setSourceCodingWasmFromWasmLib } from "./wrappers/sourceCoding";
import { setWasmFromWasmLib as setStatisticsWasmFromWasmLib } from "./wrappers/statistics";
// </inspector:wasm-bindings>

export function bindWasmFromWasmLib(wasmLib: unknown) {
	// <inspector:wasm-bind-calls>
	setAlgebraicWasmFromWasmLib(wasmLib);
	setCodingWasmFromWasmLib(wasmLib);
	setCommonWasmFromWasmLib(wasmLib);
	setConcreteMathWasmFromWasmLib(wasmLib);
	setFiniteFieldWasmFromWasmLib(wasmLib);
	setLinalgWasmFromWasmLib(wasmLib);
	setLtiSystemsWasmFromWasmLib(wasmLib);
	setMachineLearningWasmFromWasmLib(wasmLib);
	setPolynomialWasmFromWasmLib(wasmLib);
	setSignalProcessingWasmFromWasmLib(wasmLib);
	setSourceCodingWasmFromWasmLib(wasmLib);
	setStatisticsWasmFromWasmLib(wasmLib);
	// </inspector:wasm-bind-calls>
}

// <inspector:type-api-exports>
export { DtoPoint } from "./wrappers/coding";
export type { DtoPointDto, DtoLabelDto } from "./wrappers/coding";
export { RationalMatrix, RationalMatrixDto, ExactMatrix, NumericMatrix } from "./wrappers/linalg";
export type { RationalValueDto, RationalMatrixValueDto, ExactMatrixValueDto, ExactLuDto, ExactQrDto, ExactSvdDto, ExactEigenDto, NumericMatrixValueDto, NumericLuDto, NumericQrDto, NumericSvdDto, NumericEigenDto } from "./wrappers/linalg";
export { ExactPolynomial } from "./wrappers/polynomial";
export type { ExactPolynomialValueDto, FormattedRootDto, PolynomialRootsDto } from "./wrappers/polynomial";
export { KalmanStep, LinearSystem, RegressionData, KalmanSeries, MixtureData, BayesianData, BayesianPrecisionData, BayesianEmData, StatSample, SamplePair, SampleGroups, CountTable, GoodnessOfFit, Proportion, ProportionPair } from "./wrappers/statistics";
export type { KalmanStepValueDto, KalmanStepResultDto, LinearSystemValueDto, RegressionDataValueDto, KalmanSeriesValueDto, MixtureDataValueDto, BayesianDataValueDto, BayesianPrecisionDataValueDto, BayesianEmDataValueDto, DescriptiveStatsDto, TestResultDto, RegressionResultDto, LogisticRegressionDto, KalmanFilterRunDto, GaussianMixtureFitDto, RegularizedRegressionDto, BayesianPosteriorDto, BayesianEmDto, StatSampleValueDto, SamplePairValueDto, SampleGroupsValueDto, CountTableValueDto, GoodnessOfFitValueDto, ProportionValueDto, ProportionPairValueDto } from "./wrappers/statistics";
// </inspector:type-api-exports>

// <inspector:generated-api-exports>
export * as algebraicClasses from "./api/algebraicApi";
export * as apiRuntime from "./api/runtime";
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
