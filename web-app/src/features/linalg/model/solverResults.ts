import type { LinalgOpMode } from "../LinalgOperations";

export interface ResultItem {
    label: string;
    value: string; // Plain text or CSV for saving
    latex: string; // LaTeX for display
    plainFactor?: string; // Standard plain text factor (for multiplication)
    kind?: string;
}

export const legacyMatrixItems = (result: string, mode: LinalgOpMode): ResultItem[] => {
    // Default case (inv, add, mul, etc.)
    let factorLatex = "";
    let factorPlain = "";
    let matrixCsv = result;

    if (result.includes("#")) {
        const [fPart, mPart] = result.split("#");
        matrixCsv = mPart;
        if (fPart.includes("|")) {
            const [flatex, fplain] = fPart.split("|");
            factorLatex = flatex;
            factorPlain = fplain;
        } else {
            factorLatex = fPart;
            factorPlain = fPart;
        }
    }

    const labelMap: Record<string, string> = {
        inv: "$A^{-1}$",
        add: "$A + B$",
        mul: "$AB$"
    };
    const label = labelMap[mode] || "Result";
    const itemLatex = matrixToLatex(matrixCsv, factorLatex);

    return [{
        label,
        value: matrixCsv, // Clean CSV only
        latex: itemLatex,
        plainFactor: factorPlain || undefined
    }];
};

export const matrixToLatex = (csv: string, factor?: string) => {
    if (!csv || csv === "NA" || csv === "\\mathrm{NA}") return "\\mathrm{NA}";
    const rows = csv.split(";").map(r => r.split(","));
    const latexRows = rows.map(r => r.join(" & ")).join(" \\\\ ");
    const matrixLatex = `\\begin{pmatrix} ${latexRows} \\end{pmatrix}`;

    return factor ? (factor === "1" ? matrixLatex : `${factor} ${matrixLatex}`) : matrixLatex;
};
