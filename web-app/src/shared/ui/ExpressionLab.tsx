"use client";

import { useState } from "react";
import {
  linalgExpression,
  polynomialExpression,
  ltiSystemsExpression,
  concreteMathExpression,
  statisticsExpression,
  finiteFieldExpression,
  signalProcessingExpression,
} from "@my-project/client-sdk";
import { Page } from "../../design/layouts/Page";
import { ThemeSwitcher } from "../../design/features/ThemeSwitcher";
import { Stack } from "../../design/primitives/Stack";
import { Button } from "../../design/baseComponents/Button";
import { Text } from "../../design/baseComponents/Text";
import { Input } from "../../design/baseComponents/Input";
import { TextArea } from "../../design/baseComponents/TextArea";
import { AppMenu } from "../nav/AppMenu";
import { ensureClientSdkReady } from "../wasm/ensureClientSdkReady";
import { useVariableManagerStore } from "../../stores/variableManager/store";

const labs = {
  linalg: [
    "行列",
    "A^-1*B",
    "A=1,2;0,1\nB=2,0;0,4",
    "列はカンマ、行はセミコロンで区切ります。det、inv、trace、transpose、整数乗に対応します。",
    linalgExpression,
  ],
  polynomial: [
    "多項式",
    "diff(P)",
    "P=1,2,3",
    "定数項から次数の低い順に係数を並べます。diff で微分できます。",
    polynomialExpression,
  ],
  ltiSystems: [
    "伝達関数",
    "feedback(G,H)",
    "G=1|1,1\nH=1|1,2",
    "分子と分母の係数を | で区切ります。積は直列、和は並列です。",
    ltiSystemsExpression,
  ],
  concreteMath: [
    "離散数学",
    "gcd(a,b)",
    "a=12\nb=18",
    "gcd で最大公約数を求めます。",
    concreteMathExpression,
  ],
  statistics: [
    "統計",
    "normal_cdf(x,0,1)",
    "x=0",
    "normal_cdf は累積確率、normal_pdf は密度です。値、平均、標準偏差を指定します。",
    statisticsExpression,
  ],
  signalProcessing: [
    "信号処理",
    "db(x)",
    "x=10",
    "振幅比を db でデシベルに変換します。sin、cos、exp も使えます。",
    signalProcessingExpression,
  ],
  finiteField: [
    "有限体 GF(5)",
    "inv(x)",
    "x=2",
    "5 を法とする四則演算と逆元 inv に対応します。",
    finiteFieldExpression,
  ],
} as const;

export function ExpressionLab({ domain }: { domain: keyof typeof labs }) {
  const [title, example, defaults, help, evaluate] = labs[domain];
  const [formula, setFormula] = useState<string>(example);
  const [definitions, setDefinitions] = useState<string>(defaults);
  const [output, setOutput] = useState("");
  const [busy, setBusy] = useState(false);
  const entries = useVariableManagerStore((s) => s.entries);
  const saved = entries.filter((e) => e.kind.split(".")[0] === domain);

  async function run() {
    setBusy(true);
    try {
      await ensureClientSdkReady();
      setOutput("結果 " + evaluate(formula, definitions));
    } catch (error) {
      setOutput("計算できませんでした " + String(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <Page
      title={title + "の数式入力"}
      leading={<AppMenu />}
      actions={<ThemeSwitcher />}
    >
      <Stack gap="md" className="max-w-3xl mx-auto">
        <Text>{help}</Text>
        <Text>一時変数 1行に1つずつ 名前=値 の形式で入力してください。</Text>
        <TextArea
          aria-label="一時変数"
          disabled={busy}
          value={definitions}
          onChange={(e) => {
            setDefinitions(e.target.value);
            setOutput("");
          }}
        />
        {saved.map((entry) => (
          <Button
            disabled={busy}
            key={entry.id}
            onClick={() => {
              const name =
                entry.name
                  .replace(/[^a-zA-Z0-9_]/g, "_")
                  .replace(/^(\d)/, "_$1") || "X";
              const lines = definitions.split("\n");
              let alias = name;
              let i = 1;
              while (lines.some((line) => line.split("=")[0].trim() === alias))
                alias = name + i++;
              setDefinitions([...lines, alias + "=" + entry.value].join("\n"));
              setOutput("");
            }}
          >
            保存変数を追加 {entry.name}
          </Button>
        ))}
        <Text>数式 AB は1つの変数です。積には A*B や A(B+C) を使います。</Text>
        <Input
          aria-label="数式"
          disabled={busy}
          value={formula}
          onChange={(e) => {
            setFormula(e.target.value);
            setOutput("");
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.nativeEvent.isComposing) void run();
          }}
        />
        <Button onClick={run} disabled={busy}>
          計算する
        </Button>
        <Text aria-live="polite" className="break-all font-mono">
          {output}
        </Text>
      </Stack>
    </Page>
  );
}
