"use client";
import { Stack } from "../../../design/primitives/Stack";
import { Flex } from "../../../design/primitives/Flex";
import { Button } from "../../../design/baseComponents/Button";
import { Text } from "../../../design/baseComponents/Text";
import { Markdown } from "../../../design/baseComponents/Markdown";
import { Divider } from "../../../design/baseComponents/Divider";
import { View } from "../../../design/primitives/View";
import { UnaryOperationLayout } from "../../../shared/layouts/UnaryOperationLayout";
import { LinalgCoeffType, LinalgOpMode, LinalgGroupKey } from "../LinalgOperations";
import { MatrixInput } from "../ui/MatrixInput";
import { CopyIconButton } from "../../../shared/ui/CopyIconButton";
import { SaveVariableIconButton } from "../../../shared/variable-manager/SaveVariableIconButton";
import { useMatrixSolver } from "../hooks/useMatrixSolver";
import type { ResultItem } from "../model/solverResults";

type Props = {
    mode: LinalgOpMode;
    coeffType: LinalgCoeffType;
    group: LinalgGroupKey;
    startIndex?: number;
};

function ResultCard({ item }: { item: ResultItem }) {
    return (
        <Stack gap="xs" className="bg-white dark:bg-slate-900 p-4 rounded-md shadow-sm border border-slate-100 dark:border-slate-800">
            <Flex align="center" justify="between">
                <View className="font-mono font-bold text-slate-600 dark:text-slate-400">
                    <Markdown>{item.label}</Markdown>
                </View>
                <Flex align="center" gap="xs">
                    <SaveVariableIconButton
                        kind={item.kind ?? "linalg.matrix"}
                        value={item.value}
                        suggestedName={item.label.replace(/[^a-zA-Z0-9]/g, '_')}
                        variant="solid"
                        color="primary"
                        size="sm"
                    />
                    <CopyIconButton
                        text={item.value}
                        variant="solid"
                        color="primary"
                        size="sm"
                    />
                </Flex>
            </Flex>
            <View className="overflow-x-auto pt-4 border-t border-slate-50 dark:border-slate-800">
                <Markdown className="text-2xl py-2">{`$$${item.latex}$$`}</Markdown>
            </View>
        </Stack>
    );
}

export const LinalgSolverOperation = ({ mode, coeffType, group, startIndex = 1 }: Props) => {
    const {
        rowsA, colsA, dataA, rowsB, colsB, dataB, updateCellA, updateCellB,
        handleResizeA, handleResizeB, canSelectNumericMethod, numericUnaryMethod,
        setNumericUnaryMethod, onRun, loading, result, warning, error,
        verificationItems, verificationLatex,
    } = useMatrixSolver(mode, coeffType, group);
    const modeLabelMap: Record<string, string> = {
        inv: "逆行列",
        eigenvalues: "固有値分解",
        lu: "LU分解",
        qr: "QR分解",
        svd: "特異値分解 (SVD)",
        add: "行列加算",
        mul: "行列乗算",
    };

    const modeDescMap: Record<string, string> = {
        inv: "入力行列の逆行列を計算します。",
        eigenvalues: "固有値と固有ベクトル（対応可能範囲）を計算します。",
        lu: "行列を下三角行列 L と上三角行列 U に分解します。",
        qr: "行列を直交行列 Q と上三角行列 R に分解します。",
        svd: "行列を U, S, V に分解し、特異値構造を確認します。",
        add: "2つの行列を要素ごとに加算します。",
        mul: "2つの行列を積として計算します。",
    };

    const coeffLabel = coeffType === "numeric" ? "数値" : coeffType === "rational" ? "有理数" : "記号";
    const settingBlock = startIndex > 1 ? undefined : (
        <Stack gap="sm">
            <Text weight="semibold" variant="detail">行列演算</Text>
            <Text variant="detail" color="secondary">{modeDescMap[mode] ?? "行列演算を実行します。"}</Text>
            <Text variant="xs" color="secondary">
                演算: {modeLabelMap[mode] ?? mode} / 入力構成: {group === "binary" ? "二項" : "単項"} / 係数型: {coeffLabel}
            </Text>
        </Stack>
    );

    const inputBlock = (
        <Stack gap="sm">
            <MatrixInput
                label="行列 $A$"
                rows={rowsA} cols={colsA}
                data={dataA}
                onChange={updateCellA}
                onResize={handleResizeA}
                coeffType={coeffType}
            />

            {group === "binary" && (
                <MatrixInput
                    label="行列 $B$"
                    rows={rowsB} cols={colsB}
                    data={dataB}
                    onChange={updateCellB}
                    onResize={handleResizeB}
                    coeffType={coeffType}
                />
            )}
        </Stack>
    );

    const actionBlock = (
        <Stack gap="sm">
            {canSelectNumericMethod ? (
                <Flex justify="center" className="items-center gap-2 flex-wrap">
                    <Text weight="semibold" className="text-slate-600 dark:text-slate-400">解法:</Text>
                    <Stack direction="row" gap="xs" className="items-center bg-slate-100 dark:bg-slate-800 p-1 rounded-lg border border-slate-300 dark:border-slate-600">
                        <Button
                            size="sm"
                            variant={numericUnaryMethod === "numeric" ? "solid" : "ghost"}
                            onClick={() => setNumericUnaryMethod("numeric")}
                            className={numericUnaryMethod === "numeric" ? "bg-white text-slate-800 shadow" : "text-slate-500"}
                        >
                            数値計算
                        </Button>
                        <Button
                            size="sm"
                            variant={numericUnaryMethod === "exact" ? "solid" : "ghost"}
                            onClick={() => setNumericUnaryMethod("exact")}
                            className={numericUnaryMethod === "exact" ? "bg-white text-slate-800 shadow" : "text-slate-500"}
                        >
                            厳密計算
                        </Button>
                    </Stack>
                </Flex>
            ) : null}
            <Flex justify="center" className="py-2">
                <Button onClick={onRun} disabled={loading} className="px-8 shadow-md">
                    {loading ? "計算中..." : "計算する"}
                </Button>
            </Flex>
            {error && <Text className="text-red-500 text-center font-medium mt-2">{error}</Text>}
            {warning && <Text className="text-amber-600 dark:text-amber-400 text-center font-medium mt-2">{warning}</Text>}
        </Stack>
    );

    const outputBlock =
        result !== null ? (
            <Stack gap="md">
                <Stack gap="md">
                    {result.map(item => <ResultCard key={item.label} item={item} />)}
                    {mode === "eigenvalues" && !result.some(item => item.kind === "linalg.vector") && (
                        <Text variant="detail" className="text-slate-500 italic px-2">
                            ※ この計算では固有値のみを表示しています。
                        </Text>
                    )}
                </Stack>
            </Stack>
        ) : (
            <Text color="muted">実行すると結果がここに表示されます。</Text>
        );

    const verificationBlock =
        verificationLatex ? (
            <View bg="muted" rounded="lg" padding="lg" className="bg-opacity-20 border border-slate-200 dark:border-slate-800">
                <Stack gap="lg">
                    <View className="overflow-x-auto py-2">
                        <Markdown className="text-2xl text-center">
                            {`$$ ${verificationLatex} $$`}
                        </Markdown>
                    </View>

                    {verificationItems.length > 0 && <Divider />}

                    <Stack gap="md">
                        {verificationItems.map(item => <ResultCard key={item.label} item={item} />)}
                    </Stack>
                </Stack>
            </View>
        ) : undefined;

    return <UnaryOperationLayout setting={settingBlock} input={inputBlock} action={actionBlock} output={outputBlock} verification={verificationBlock} startIndex={startIndex} />;
};
