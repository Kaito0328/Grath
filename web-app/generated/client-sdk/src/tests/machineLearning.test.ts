/* eslint-disable */
// --- Auto-generated TS Tests (Api wrapper style) ---
import { describe, it, expect, beforeAll } from 'vitest';
import * as machineLearning from '../wrappers/machineLearning';

function normalizeJsonNumbers(value: unknown): unknown {
  if (typeof value === 'number') {
    return Number(value.toPrecision(12));
  }
  if (Array.isArray(value)) {
    return value.map((item) => normalizeJsonNumbers(item));
  }
  if (value && typeof value === 'object') {
    return Object.fromEntries(
      Object.entries(value as Record<string, unknown>).map(([key, item]) => [key, normalizeJsonNumbers(item)])
    );
  }
  return value;
}

describe('machine-learning wasm integration', () => {
  beforeAll(async () => {
    const wasm = await import('wasm-lib');
    machineLearning.setWasmFromWasmLib(wasm);
  });

  describe('MachineLearningApi::predict_classes', () => {
    it('case 1', () => {
      const arg0 = new Float64Array([0, 0, 0, 0, 0, 0, 0]);
      const arg1 = new Float64Array([1, 2]);
      const arg2 = 2;
      const arg3 = 1;
      const arg4 = 2;
      const result = machineLearning.predictClasses(arg0, arg1, arg2, arg3, arg4);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("0.5,0.5");
    });
  });

  describe('MachineLearningApi::train_epoch', () => {
    it('case 1', () => {
      const arg0 = new Float64Array([0, 0, 0, 0, 0, 0, 0]);
      const arg1 = new Float64Array([1, 2]);
      const arg2 = new Float64Array([1]);
      const arg3 = 2;
      const arg4 = 1;
      const arg5 = 2;
      const arg6 = 0.2;
      const result = machineLearning.trainEpoch(arg0, arg1, arg2, arg3, arg4, arg5, arg6);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("0,0,0,0,-0.1,0,0.1");
    });
  });

});
