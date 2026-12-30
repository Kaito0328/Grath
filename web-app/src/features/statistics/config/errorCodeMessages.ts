import {
	errorToDisplayMessage,
	type ErrorCodeMessageMap,
	type ErrorToDisplayMessageOptions,
} from "../../../shared/errors/appError";

import { commonErrorCodeMessageMap } from "../../../shared/errors/commonErrorCodeMessages";
import { generatedStatisticsErrorCodeMessageMap } from "./errorCodeMessages.generated";

// Manual overrides live here.
// - Keys should match Rust error `code` values.
// - Values can be locale-specific.

const overrides: ErrorCodeMessageMap = {
	STATISTICS_EMPTY_INPUT: { ja: "データを入力してください。", en: "Enter data." },
	STATISTICS_INVALID_PARAMETER: {
		ja: "入力値と行列のサイズを確認してください。",
		en: "Check the input values and matrix dimensions.",
	},
	STATISTICS_DOMAIN_ERROR: {
		ja: "この条件では計算できません。入力値を確認してください。",
		en: "The calculation is undefined for these inputs.",
	},
};

export const statisticsErrorCodeMessageMap: ErrorCodeMessageMap = {
	...commonErrorCodeMessageMap,
	...generatedStatisticsErrorCodeMessageMap,
	...overrides,
};

export function statisticsErrorToDisplayMessage(err: unknown, options?: ErrorToDisplayMessageOptions): string {
	const merged = options?.codeMessageMap
		? { ...statisticsErrorCodeMessageMap, ...options.codeMessageMap }
		: statisticsErrorCodeMessageMap;

	return errorToDisplayMessage(err, { ...options, codeMessageMap: merged });
}
