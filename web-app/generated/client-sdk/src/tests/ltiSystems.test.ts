/* eslint-disable */
// --- Auto-generated TS Tests (Api wrapper style) ---
import { describe, it, expect, beforeAll } from 'vitest';
import * as ltiSystems from '../wrappers/ltiSystems';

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

describe('lti-systems wasm integration', () => {
  beforeAll(async () => {
    const wasm = await import('wasm-lib');
    ltiSystems.setWasmFromWasmLib(wasm);
  });

  describe('LtiSystemsApi::evaluate_transfer_expression', () => {
    it('case 1', () => {
      const arg0 = "G";
      const arg1 = "G=1|1,1";
      const result = ltiSystems.evaluateTransferExpression(arg0, arg1);
      expect(String(result)).toBe("numerator=1;denominator=1,1");
    });
  });

  describe('LtiSystemsApi::frequency_response', () => {
    it('case 1', () => {
      const arg0 = "G";
      const arg1 = "G=1|1,1";
      const arg2 = new Float64Array([0, 1, 2]);
      const result = ltiSystems.frequencyResponse(arg0, arg1, arg2);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("1,0,0.5,-0.5,0.2,-0.4");
    });
    it('case 2', () => {
      const arg0 = "feedback(G,1)";
      const arg1 = "G=1|1,1";
      const arg2 = new Float64Array([0, 2]);
      const result = ltiSystems.frequencyResponse(arg0, arg1, arg2);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("0.5,0,0.25,-0.25");
    });
    it('case 3', () => {
      const arg0 = "G*G";
      const arg1 = "G=1|1,1";
      const arg2 = new Float64Array([1]);
      const result = ltiSystems.frequencyResponse(arg0, arg1, arg2);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("0,-0.5");
    });
  });

});
