/* eslint-disable */
// --- Auto-generated TS Tests (Api wrapper style) ---
import { describe, it, expect, beforeAll } from 'vitest';
import * as polynomial from '../wrappers/polynomial';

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

describe('polynomial wasm integration', () => {
  beforeAll(async () => {
    const wasm = await import('wasm-lib');
    polynomial.setWasmFromWasmLib(wasm);
  });

  describe('ExactPolynomialApi::solve', () => {
    it('case 1', () => {
      const receiver = polynomial.ExactPolynomial.fromDto({"coefficients": ["1", "-2", "1"]});
      const result = receiver.solve();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"roots\":[{\"latex\":\"1\",\"text\":\"1\"},{\"latex\":\"1\",\"text\":\"1\"}]}")));
    });
    it('case 2', () => {
      const receiver = polynomial.ExactPolynomial.fromDto({"coefficients": ["6", "-5", "1"]});
      const result = receiver.solve();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"roots\":[{\"latex\":\"2\",\"text\":\"2\"},{\"latex\":\"3\",\"text\":\"3\"}]}")));
    });
  });

  describe('PolynomialApi::evaluate_expression', () => {
    it('case 1', () => {
      const arg0 = "diff(P)";
      const arg1 = "P=1,2,3";
      const result = polynomial.evaluateExpression(arg0, arg1);
      expect(String(result)).toBe("2,6");
    });
  });

  describe('PolynomialApi::find_roots_symbolic_expr', () => {
    it('case 1', () => {
      const arg0 = "[c, b, a]";
      const result = polynomial.findRootsSymbolicExpr(arg0);
      expect(String(result)).toBe("a^{-1}(1/2(b^{2} + -4ac)^{1/2} + -1/2b),a^{-1}(-1/2(b^{2} + -4ac)^{1/2} + -1/2b)");
    });
    it('case 2', () => {
      const arg0 = "[1, 0, 1]";
      const result = polynomial.findRootsSymbolicExpr(arg0);
      expect(String(result)).toBe("1/2*-4^{1/2},-1/2*-4^{1/2}");
    });
  });

  describe('PolynomialApi::solve_rational', () => {
    it('case 1', () => {
      const arg0 = "1,-2,1";
      const result = polynomial.solveRational(arg0);
      expect(String(result)).toBe("[{\"latex\":\"1\",\"text\":\"1\"},{\"latex\":\"1\",\"text\":\"1\"}]");
    });
    it('case 2', () => {
      const arg0 = "6,-5,1";
      const result = polynomial.solveRational(arg0);
      expect(String(result)).toBe("[{\"latex\":\"2\",\"text\":\"2\"},{\"latex\":\"3\",\"text\":\"3\"}]");
    });
  });

});
