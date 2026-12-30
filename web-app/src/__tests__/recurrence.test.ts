import { beforeAll, expect, it } from "vitest";
import * as wasm from "wasm-lib";
import { bindWasmFromWasmLib, ConcreteMathHelper } from "@my-project/client-sdk";
import { SymbolicExpr } from "@my-project/client-sdk/api/algebraicApi";

beforeAll(() => bindWasmFromWasmLib(wasm));

const rational = (n: number) => ({ numer: String(n), denom: "1" });
const expr = (n: number) => ({ kind: "Rational" as const, ...rational(n) });
const complex = (re: number) => ({ re, im: 0 });

it.each([0, 1])("uses right-hand coefficients for a(n) = 2a(n-1) + %i", async (forcing) => {
    const symbolic = await ConcreteMathHelper.solveRecurrenceSymbolic(
        [rational(2)], [expr(1)], forcing ? [{ poly: [expr(forcing)], base: rational(1) }] : [],
    );
    const terms = forcing ? [{ polynomial: [complex(forcing)], base: complex(1) }] : [];
    const closed = await ConcreteMathHelper.solveRecurrence([2], [1], terms);
    for (const n of [2, 3]) {
        const expected = (1 + forcing) * 2 ** n - forcing;
        const term = await SymbolicExpr.fromDTO(symbolic).substitute("n", SymbolicExpr.fromDTO(expr(n)));
        expect((await term.simplify()).toString()).toBe(String(expected));
        expect((await ConcreteMathHelper.evalClosedForm(closed, n)).re).toBeCloseTo(expected);
        expect((await ConcreteMathHelper.evalRecurrenceIterative([2], [1], n, terms)).re).toBe(expected);
    }
});
