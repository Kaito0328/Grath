/* eslint-disable */
// --- Auto-generated TS Tests (Api wrapper style) ---
import { describe, it, expect, beforeAll } from 'vitest';
import * as concreteMath from '../wrappers/concreteMath';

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

describe('concrete-math wasm integration', () => {
  beforeAll(async () => {
    const wasm = await import('wasm-lib');
    concreteMath.setWasmFromWasmLib(wasm);
  });

  describe('ConcreteMathApi::arithmetic_geometric_sum', () => {
    it('case 1', () => {
      const arg0 = 2;
      const arg1 = 3;
      const arg2 = 1;
      const arg3 = 3;
      const result = concreteMath.arithmeticGeometricSum(arg0, arg1, arg2, arg3);
      expect(String(result)).toBe("26");
    });
    it('case 2', () => {
      const arg0 = 2;
      const arg1 = 3;
      const arg2 = 2;
      const arg3 = 3;
      const result = concreteMath.arithmeticGeometricSum(arg0, arg1, arg2, arg3);
      expect(String(result)).toBe("132");
    });
    it('case 3', () => {
      const arg0 = 2;
      const arg1 = 3;
      const arg2 = -1;
      const arg3 = 3;
      const result = concreteMath.arithmeticGeometricSum(arg0, arg1, arg2, arg3);
      expect(String(result)).toBe("-6");
    });
  });

  describe('ConcreteMathApi::evaluate_expression', () => {
    it('case 1', () => {
      const arg0 = "gcd(12,18)";
      const arg1 = "";
      const result = concreteMath.evaluateExpression(arg0, arg1);
      expect(String(result)).toBe("6");
    });
  });

  describe('ConcreteMathApi::nt_factorize', () => {
    it('case 1', () => {
      const arg0 = "84";
      const result = concreteMath.ntFactorize(arg0);
      expect(String(result)).toBe("{\\\"factors\\\":[{\\\"p\\\":\\\"2\\\",\\\"exp\\\":2},{\\\"p\\\":\\\"3\\\",\\\"exp\\\":1},{\\\"p\\\":\\\"7\\\",\\\"exp\\\":1}]}");
    });
  });

  describe('ConcreteMathApi::nt_gcd', () => {
    it('case 1', () => {
      const arg0 = 48;
      const arg1 = 18;
      const result = concreteMath.ntGcd(arg0, arg1);
      expect(String(result)).toBe("6");
    });
  });

  describe('ConcreteMathApi::nt_is_prime', () => {
    it('case 1', () => {
      const arg0 = "97";
      const result = concreteMath.ntIsPrime(arg0);
      expect(String(result)).toBe("true");
    });
  });

  describe('ConcreteMathApi::nt_lcm', () => {
    it('case 1', () => {
      const arg0 = 48;
      const arg1 = 18;
      const result = concreteMath.ntLcm(arg0, arg1);
      expect(String(result)).toBe("144");
    });
  });

  describe('ConcreteMathApi::nt_mod_inverse', () => {
    it('case 1', () => {
      const arg0 = 3;
      const arg1 = 11;
      const result = concreteMath.ntModInverse(arg0, arg1);
      expect(String(result)).toBe("4");
    });
  });

  describe('ConcreteMathApi::nt_mod_pow', () => {
    it('case 1', () => {
      const arg0 = 2;
      const arg1 = 10;
      const arg2 = 1000;
      const result = concreteMath.ntModPow(arg0, arg1, arg2);
      expect(String(result)).toBe("24");
    });
  });

  describe('ConcreteMathApi::nt_phi', () => {
    it('case 1', () => {
      const arg0 = 36;
      const result = concreteMath.ntPhi(arg0);
      expect(String(result)).toBe("12");
    });
  });

  describe('ConcreteMathApi::sf_beta', () => {
    it('case 1', () => {
      const arg0 = 2;
      const arg1 = 3;
      const result = concreteMath.sfBeta(arg0, arg1);
      const expected = Number("0.08333333333333333");
      expect(Number.isFinite(result)).toBe(true);
      expect(Math.abs(result - expected)).toBeLessThanOrEqual(1e-12 * Math.max(1, Math.abs(result), Math.abs(expected)));
    });
  });

  describe('ConcreteMathApi::sf_erf', () => {
    it('case 1', () => {
      const arg0 = 0;
      const result = concreteMath.sfErf(arg0);
      const expected = Number("0");
      expect(Number.isFinite(result)).toBe(true);
      expect(Math.abs(result - expected)).toBeLessThanOrEqual(1e-12 * Math.max(1, Math.abs(result), Math.abs(expected)));
    });
  });

  describe('ConcreteMathApi::sf_gamma', () => {
    it('case 1', () => {
      const arg0 = 5;
      const result = concreteMath.sfGamma(arg0);
      const expected = Number("24");
      expect(Number.isFinite(result)).toBe(true);
      expect(Math.abs(result - expected)).toBeLessThanOrEqual(1e-12 * Math.max(1, Math.abs(result), Math.abs(expected)));
    });
  });

  describe('ConcreteMathApi::sf_log_gamma', () => {
    it('case 1', () => {
      const arg0 = 3;
      const result = concreteMath.sfLogGamma(arg0);
      const expected = Number("0.6931471805599453");
      expect(Number.isFinite(result)).toBe(true);
      expect(Math.abs(result - expected)).toBeLessThanOrEqual(1e-12 * Math.max(1, Math.abs(result), Math.abs(expected)));
    });
  });

  describe('ConcreteMathApi::sf_regularized_gamma', () => {
    it('case 1', () => {
      const arg0 = 1;
      const arg1 = 1;
      const result = concreteMath.sfRegularizedGamma(arg0, arg1);
      const expected = Number("0.6321205588285577");
      expect(Number.isFinite(result)).toBe(true);
      expect(Math.abs(result - expected)).toBeLessThanOrEqual(1e-12 * Math.max(1, Math.abs(result), Math.abs(expected)));
    });
  });

});
