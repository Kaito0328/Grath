/* eslint-disable */
// --- Auto-generated TS Tests (Api wrapper style) ---
import { describe, it, expect, beforeAll } from 'vitest';
import * as linalg from '../wrappers/linalg';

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

describe('linalg wasm integration', () => {
  beforeAll(async () => {
    const wasm = await import('wasm-lib');
    linalg.setWasmFromWasmLib(wasm);
  });

  describe('ExactMatrixApi::eigenvalues_rational', () => {
    it('case 1', () => {
      const receiver = linalg.ExactMatrix.fromDto({"values":[["1/2"]]});
      const result = receiver.eigenvaluesRational();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"values\":[\"1/2\"]}")));
    });
  });

  describe('ExactMatrixApi::lu_rational', () => {
    it('case 1', () => {
      const receiver = linalg.ExactMatrix.fromDto({"values":[["2","1"],["1","3"]]});
      const result = receiver.luRational();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"lower\":[[\"1\",\"0\"],[\"1/2\",\"1\"]],\"upper\":[[\"2\",\"1\"],[\"0\",\"5/2\"]]}")));
    });
  });

  describe('ExactMatrixApi::lu_symbolic', () => {
    it('case 1', () => {
      const receiver = linalg.ExactMatrix.fromDto({"values":[["1","x"],["0","1"]]});
      const result = receiver.luSymbolic();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"lower\":[[\"1\",\"0\"],[\"0\",\"1\"]],\"upper\":[[\"1\",\"x\"],[\"0\",\"1\"]]}")));
    });
  });

  describe('ExactMatrixApi::qr_symbolic', () => {
    it('case 1', () => {
      const receiver = linalg.ExactMatrix.fromDto({"values":[["1"]]});
      const result = receiver.qrSymbolic();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"q\":[[\"1\"]],\"r\":[[\"1\"]]}")));
    });
  });

  describe('ExactMatrixApi::svd_symbolic', () => {
    it('case 1', () => {
      const receiver = linalg.ExactMatrix.fromDto({"values":[["1"]]});
      const result = receiver.svdSymbolic();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"u\":[[\"1\"]],\"s\":[[\"1\"]],\"v\":[[\"1\"]]}")));
    });
  });

  describe('LinalgApi::add_rational', () => {
    it('case 1', () => {
      const arg0 = "1/2,1/2;1/2,1/2";
      const arg1 = "1/2,1/2;1/2,1/2";
      const result = linalg.addRational(arg0, arg1);
      expect(String(result)).toBe("1,1;1,1");
    });
  });

  describe('LinalgApi::add_symbolic', () => {
    it('case 1', () => {
      const arg0 = "a,b;c,d";
      const arg1 = "x,y;z,w";
      const result = linalg.addSymbolic(arg0, arg1);
      expect(String(result)).toBe("a + x,b + y;c + z,d + w");
    });
  });

  describe('LinalgApi::evaluate_expression', () => {
    it('case 1', () => {
      const arg0 = "A^2";
      const arg1 = "A=1,0;0,2";
      const result = linalg.evaluateExpression(arg0, arg1);
      expect(String(result)).toBe("1,0;0,4");
    });
  });

  describe('LinalgApi::inverse_exact_rational', () => {
    it('case 1', () => {
      const arg0 = "1,2;3,4";
      const result = linalg.inverseExactRational(arg0);
      expect(String(result)).toBe("-2,1;3/2,-1/2");
    });
  });

  describe('LinalgApi::inverse_exact_symbolic', () => {
    it('case 1', () => {
      const arg0 = "a,b;c,d";
      const result = linalg.inverseExactSymbolic(arg0);
      expect(String(result)).toBe("-d(-ad + bc)^{-1},b(-ad + bc)^{-1};c(-ad + bc)^{-1},-a(-ad + bc)^{-1}");
    });
  });

  describe('LinalgApi::lu_exact_rational', () => {
    it('case 1', () => {
      const arg0 = "1,2;3,4";
      const result = linalg.luExactRational(arg0);
      expect(String(result)).toBe("1,0;3,1|1,2;0,-2");
    });
  });

  describe('LinalgApi::lu_exact_symbolic', () => {
    it('case 1', () => {
      const arg0 = "a,b;c,d";
      const result = linalg.luExactSymbolic(arg0);
      expect(String(result)).toBe("1,0;ca^{-1},1|a,b;0,d + -bca^{-1}");
    });
  });

  describe('LinalgApi::mul_rational', () => {
    it('case 1', () => {
      const arg0 = "1,2;3,4";
      const arg1 = "1,0;0,1";
      const result = linalg.mulRational(arg0, arg1);
      expect(String(result)).toBe("1,2;3,4");
    });
  });

  describe('LinalgApi::mul_symbolic', () => {
    it('case 1', () => {
      const arg0 = "a,b;c,d";
      const arg1 = "x,y;z,w";
      const result = linalg.mulSymbolic(arg0, arg1);
      expect(String(result)).toBe("ax + bz,ay + bw;cx + dz,cy + dw");
    });
  });

  describe('NumericMatrixApi::eigen', () => {
    it('case 1', () => {
      const receiver = linalg.NumericMatrix.fromDto({"values":[[2.5]]});
      const result = receiver.eigen();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"values\":[2.5],\"vectors\":[[1]]}")));
    });
  });

  describe('NumericMatrixApi::lu', () => {
    it('case 1', () => {
      const receiver = linalg.NumericMatrix.fromDto({"values":[[2,1],[1,3]]});
      const result = receiver.lu();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"lower\":[[1,0],[0.5,1]],\"upper\":[[2,1],[0,2.5]]}")));
    });
  });

  describe('NumericMatrixApi::qr', () => {
    it('case 1', () => {
      const receiver = linalg.NumericMatrix.fromDto({"values":[[2,1],[0,3]]});
      const result = receiver.qr();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"q\":[[1,0],[0,1]],\"r\":[[2,1],[0,3]]}")));
    });
  });

  describe('NumericMatrixApi::svd', () => {
    it('case 1', () => {
      const receiver = linalg.NumericMatrix.fromDto({"values":[[3,0],[0,2]]});
      const result = receiver.svd();
      expect(normalizeJsonNumbers(result)).toEqual(normalizeJsonNumbers(JSON.parse("{\"u\":[[1,0],[0,1]],\"s\":[[3,0],[0,2]],\"v\":[[1,0],[0,1]]}")));
    });
  });

  describe('RationalMatrixApi::add', () => {
    it('case 1', () => {
      const receiver = linalg.RationalMatrix.fromString("1/2,1/2;1/2,1/2");
      const arg1 = linalg.RationalMatrix.fromString("1/2,1/2;1/2,1/2");
      const result = receiver.add(arg1);
      expect(String(result)).toBe("1,1;1,1");
    });
  });

  describe('RationalMatrixApi::first', () => {
    it('case 1', () => {
      const receiver = linalg.RationalMatrix.fromString("1/2,2;3,4");
      const result = receiver.first();
      expect(String(result)).toBe("1/2");
    });
  });

  describe('RationalMatrixApi::inverse', () => {
    it('case 1', () => {
      const receiver = linalg.RationalMatrix.fromString("1,2;3,4");
      const result = receiver.inverse();
      expect(String(result)).toBe("-2,1;3/2,-1/2");
    });
  });

  describe('RationalMatrixApi::mul', () => {
    it('case 1', () => {
      const receiver = linalg.RationalMatrix.fromString("1,2;3,4");
      const arg1 = linalg.RationalMatrix.fromString("1,0;0,1");
      const result = receiver.mul(arg1);
      expect(String(result)).toBe("1,2;3,4");
    });
  });

  describe('RationalMatrixApi::rows', () => {
    it('case 1', () => {
      const receiver = linalg.RationalMatrix.fromString("1,2,3;4,5,6");
      const result = receiver.rows();
      expect(String(result)).toBe("2");
    });
  });

  describe('RationalMatrixApi::transpose', () => {
    it('case 1', () => {
      const receiver = linalg.RationalMatrix.fromString("1,2;3,4");
      const result = receiver.transpose();
      expect(String(result)).toBe("1,3;2,4");
    });
  });

  describe('RationalMatrixApi::zeros', () => {
    it('case 1', () => {
      const arg0 = 2;
      const arg1 = 3;
      const result = linalg.RationalMatrix.zeros(arg0, arg1);
      expect(String(result)).toBe("0,0,0;0,0,0");
    });
  });

  describe('RationalMatrixDtoApi::add', () => {
    it('case 1', () => {
      const receiver = linalg.RationalMatrixDto.fromDto({"values":[[{"numer":1,"denom":2},{"numer":1,"denom":2}],[{"numer":1,"denom":2},{"numer":1,"denom":2}]]});
      const arg1 = linalg.RationalMatrixDto.fromDto({"values":[[{"numer":1,"denom":2},{"numer":1,"denom":2}],[{"numer":1,"denom":2},{"numer":1,"denom":2}]]});
      const result = receiver.add(arg1);
      expect(normalizeJsonNumbers(result.toDto())).toEqual(normalizeJsonNumbers(JSON.parse("{\"values\":[[{\"numer\":1,\"denom\":1},{\"numer\":1,\"denom\":1}],[{\"numer\":1,\"denom\":1},{\"numer\":1,\"denom\":1}]]}")));
    });
  });

  describe('RationalMatrixDtoApi::inverse', () => {
    it('case 1', () => {
      const receiver = linalg.RationalMatrixDto.fromDto({"values":[[{"numer":1,"denom":1},{"numer":2,"denom":1}],[{"numer":3,"denom":1},{"numer":4,"denom":1}]]});
      const result = receiver.inverse();
      expect(normalizeJsonNumbers(result.toDto())).toEqual(normalizeJsonNumbers(JSON.parse("{\"values\":[[{\"numer\":-2,\"denom\":1},{\"numer\":1,\"denom\":1}],[{\"numer\":3,\"denom\":2},{\"numer\":-1,\"denom\":2}]]}")));
    });
  });

  describe('RationalMatrixDtoApi::transpose', () => {
    it('case 1', () => {
      const receiver = linalg.RationalMatrixDto.fromDto({"values":[[{"numer":1,"denom":1},{"numer":2,"denom":1}],[{"numer":3,"denom":1},{"numer":4,"denom":1}]]});
      const result = receiver.transpose();
      expect(normalizeJsonNumbers(result.toDto())).toEqual(normalizeJsonNumbers(JSON.parse("{\"values\":[[{\"numer\":1,\"denom\":1},{\"numer\":3,\"denom\":1}],[{\"numer\":2,\"denom\":1},{\"numer\":4,\"denom\":1}]]}")));
    });
  });

});
