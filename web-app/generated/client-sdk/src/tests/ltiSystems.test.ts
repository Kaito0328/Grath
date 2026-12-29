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

  describe('LtiSystemsApi::discrete_response', () => {
    it('case 1', () => {
      const arg0 = "G";
      const arg1 = "G=1|0,1";
      const arg2 = 1;
      const arg3 = new Float64Array([3.141592653589793]);
      const arg4 = 3;
      const result = ltiSystems.discreteResponse(arg0, arg1, arg2, arg3, arg4);
      expect(String(result)).toBe("{\"tustin\":{\"a\":[1.0,-1.0],\"b\":[0.5,0.5],\"frequency\":[[0.0,0.0]],\"poles\":[[1.0,0.0]],\"step\":[0.5,1.5,2.5]},\"zoh\":{\"a\":[1.0,-1.0],\"b\":[0.0,1.0],\"frequency\":[[-0.5,0.0]],\"poles\":[[1.0,0.0]],\"step\":[0.0,1.0,2.0]}}");
    });
    it('case 2', () => {
      const arg0 = "2";
      const arg1 = "";
      const arg2 = 0.5;
      const arg3 = new Float64Array([0, 1]);
      const arg4 = 2;
      const result = ltiSystems.discreteResponse(arg0, arg1, arg2, arg3, arg4);
      expect(String(result)).toBe("{\"tustin\":{\"a\":[1.0],\"b\":[2.0],\"frequency\":[[2.0,0.0],[2.0,0.0]],\"poles\":[],\"step\":[2.0,2.0]},\"zoh\":{\"a\":[1.0],\"b\":[2.0],\"frequency\":[[2.0,0.0],[2.0,0.0]],\"poles\":[],\"step\":[2.0,2.0]}}");
    });
    it('case 3', () => {
      const arg0 = "G";
      const arg1 = "G=1,2|0,1";
      const arg2 = 0.5;
      const arg3 = new Float64Array([6.283185307179586]);
      const arg4 = 3;
      const result = ltiSystems.discreteResponse(arg0, arg1, arg2, arg3, arg4);
      expect(String(result)).toBe("{\"tustin\":{\"a\":[1.0,-1.0],\"b\":[2.25,-1.75],\"frequency\":[[2.0,0.0]],\"poles\":[[1.0,0.0]],\"step\":[2.25,2.75,3.25]},\"zoh\":{\"a\":[1.0,-1.0],\"b\":[2.0,-1.5],\"frequency\":[[1.75,0.0]],\"poles\":[[1.0,0.0]],\"step\":[2.0,2.5,3.0]}}");
    });
  });

  describe('LtiSystemsApi::evaluate_transfer_expression', () => {
    it('case 1', () => {
      const arg0 = "G";
      const arg1 = "G=1|1,1";
      const result = ltiSystems.evaluateTransferExpression(arg0, arg1);
      expect(String(result)).toBe("numerator=1;denominator=1,1");
    });
    it('case 2', () => {
      const arg0 = "feedback((G1*G2),(G3+G4))";
      const arg1 = "G1=1|1,1\nG2=2|1\nG3=1|1\nG4=0.5|1";
      const result = ltiSystems.evaluateTransferExpression(arg0, arg1);
      expect(String(result)).toBe("numerator=2;denominator=4,1");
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
    it('case 4', () => {
      const arg0 = "feedback((G1*G2),(G3+G4))";
      const arg1 = "G1=1|1,1\nG2=2|1\nG3=1|1\nG4=0.5|1";
      const arg2 = new Float64Array([0, 4]);
      const result = ltiSystems.frequencyResponse(arg0, arg1, arg2);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("0.5,0,0.25,-0.25");
    });
    it('case 5', () => {
      const arg0 = "F";
      const arg1 = "F=2|4,1";
      const arg2 = new Float64Array([0, 4]);
      const result = ltiSystems.frequencyResponse(arg0, arg1, arg2);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("0.5,0,0.25,-0.25");
    });
  });

  describe('LtiSystemsApi::pole_zero_map', () => {
    it('case 1', () => {
      const arg0 = "G";
      const arg1 = "G=0,1|2,1";
      const result = ltiSystems.poleZeroMap(arg0, arg1);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("1,-2,0,0,0");
    });
    it('case 2', () => {
      const arg0 = "feedback(G,1)";
      const arg1 = "G=1|1,1";
      const result = ltiSystems.poleZeroMap(arg0, arg1);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("1,-2,0");
    });
  });

  describe('LtiSystemsApi::stability_margins', () => {
    it('case 1', () => {
      const arg0 = "feedback(G,H)";
      const arg1 = "G=1|0,1\nH=2";
      const arg2 = 1;
      const arg3 = 4;
      const result = ltiSystems.stabilityMargins(arg0, arg1, arg2, arg3);
      expect(String(result)).toBe("{\"denominator\":[0.0,1.0],\"feedback\":true,\"gain_crossings\":[[2.0,90.0]],\"numerator\":[2.0],\"phase_crossings\":[],\"real_axis\":false,\"unity\":false}");
    });
    it('case 2', () => {
      const arg0 = "G";
      const arg1 = "G=2|0,1,2,1";
      const arg2 = 1;
      const arg3 = 10;
      const result = ltiSystems.stabilityMargins(arg0, arg1, arg2, arg3);
      expect(String(result)).toBe("{\"denominator\":[0.0,1.0,2.0,1.0],\"feedback\":false,\"gain_crossings\":[[1.0,0.0]],\"numerator\":[2.0],\"phase_crossings\":[[1.0,0.0]],\"real_axis\":false,\"unity\":false}");
    });
    it('case 3', () => {
      const arg0 = "G";
      const arg1 = "G=1|0,1";
      const arg2 = 2;
      const arg3 = 4;
      const result = ltiSystems.stabilityMargins(arg0, arg1, arg2, arg3);
      expect(String(result)).toBe("{\"denominator\":[0.0,1.0],\"feedback\":false,\"gain_crossings\":[],\"numerator\":[1.0],\"phase_crossings\":[],\"real_axis\":false,\"unity\":false}");
    });
    it('case 4', () => {
      const arg0 = "G";
      const arg1 = "G=1.25,0,0.25|1";
      const arg2 = 1;
      const arg3 = 3;
      const result = ltiSystems.stabilityMargins(arg0, arg1, arg2, arg3);
      expect(String(result)).toBe("{\"denominator\":[1.0],\"feedback\":false,\"gain_crossings\":[[1.0,180.0],[3.0,0.0]],\"numerator\":[1.25,0.0,0.25],\"phase_crossings\":[],\"real_axis\":true,\"unity\":false}");
    });
    it('case 5', () => {
      const arg0 = "G";
      const arg1 = "G=2,0,2,0,1|1";
      const arg2 = 0.5;
      const arg3 = 2;
      const result = ltiSystems.stabilityMargins(arg0, arg1, arg2, arg3);
      expect(String(result)).toBe("{\"denominator\":[1.0],\"feedback\":false,\"gain_crossings\":[[1.0,180.0]],\"numerator\":[2.0,0.0,2.0,0.0,1.0],\"phase_crossings\":[],\"real_axis\":true,\"unity\":false}");
    });
  });

  describe('LtiSystemsApi::time_response', () => {
    it('case 1', () => {
      const arg0 = "G";
      const arg1 = "G=1|0,2";
      const arg2 = 2;
      const arg3 = 3;
      const result = ltiSystems.timeResponse(arg0, arg1, arg2, arg3);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("0,0,0.5,0.5,0.5,1,0.5");
    });
    it('case 2', () => {
      const arg0 = "G";
      const arg1 = "G=1,2|0,1";
      const arg2 = 1;
      const arg3 = 3;
      const result = ltiSystems.timeResponse(arg0, arg1, arg2, arg3);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("2,2,1,2.5,1,3,1");
    });
    it('case 3', () => {
      const arg0 = "2";
      const arg1 = "";
      const arg2 = 1;
      const arg3 = 2;
      const result = ltiSystems.timeResponse(arg0, arg1, arg2, arg3);
      const out = Array.from(result as any).join(',');
      expect(out).toBe("2,2,0,2,0");
    });
  });

});
