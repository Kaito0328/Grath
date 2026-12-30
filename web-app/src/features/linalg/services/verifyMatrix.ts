import { LinalgApi } from "@my-project/client-sdk";
import type { LinalgOpMode } from "../LinalgOperations";
import { matrixToLatex, type ResultItem } from "../model/solverResults";

const strip = (s: string) => s.includes("#") ? s.split("#")[1] : s;

function item(label: string, value: string): ResultItem {
    return { label: `$${label}$`, value, latex: matrixToLatex(value) };
}

export async function verify(mode: LinalgOpMode, factors: ResultItem[], a: string) {
    try {
        const [first, second, third] = factors;
        if (mode === "inv") {
            const product = strip(await LinalgApi.mulSymbolic(a, first.value));
            const check = first.plainFactor
                ? strip(await LinalgApi.mulSymbolic(first.plainFactor, product))
                : product;
            return { latex: "A \\times A^{-1} = I", items: [item("A \\times A^{-1}", check)] };
        }
        const compare = (name: string, product: string) => ({
            latex: `A = ${name}`,
            items: [item("A", a), item(name, strip(product))],
        });
        if (mode === "lu") return compare("LU", await LinalgApi.mulSymbolic(first.value, second.value));
        if (mode === "qr") return compare("QR", await LinalgApi.mulSymbolicComplex(first.value, second.value));
        if (mode === "svd") {
            const vh = await LinalgApi.conjTransposeSymbolic(third.value);
            const svh = await LinalgApi.mulSymbolicComplex(second.value, strip(vh));
            return compare("U S V^H", await LinalgApi.mulSymbolicComplex(first.value, strip(svh)));
        }
    } catch (error) {
        // 検算だけが失敗しても、元の分解結果は表示する。
        console.error("Verification failed", error);
    }
}
