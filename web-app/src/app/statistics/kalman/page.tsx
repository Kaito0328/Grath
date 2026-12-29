"use client";

import { useState } from "react";
import { runKalmanFilterStep } from "@my-project/client-sdk";
import { ensureClientSdkReady } from "../../../shared/wasm/ensureClientSdkReady";
import { Page } from "../../../design/layouts/Page";
import { AppMenu } from "../../../shared/nav/AppMenu";
import { ThemeSwitcher } from "../../../design/features/ThemeSwitcher";
import { Stack } from "../../../design/primitives/Stack";
import { View } from "../../../design/primitives/View";
import { Text } from "../../../design/baseComponents/Text";
import { Button } from "../../../design/baseComponents/Button";
import { Input } from "../../../design/baseComponents/Input";
import { Select } from "../../../design/baseComponents/Select";

type Matrix = number[][];
type Step = {
  predicted_state: number[];
  predicted_covariance: Matrix;
  innovation: number[];
  innovation_covariance: Matrix;
  kalman_gain: Matrix;
  filtered_state: number[];
  filtered_covariance: Matrix;
  z: number[];
};

const labels = [
  "初期状態 x",
  "初期共分散 P",
  "状態遷移 F",
  "観測行列 H",
  "プロセス雑音 Q",
  "観測雑音 R",
  "観測列 z",
];
const defaults = ["0", "4", "1", "1", "0.15", "1", "0.8;2.2;1.4;3.1;2.6;4.2"];
const csv = (a: Matrix) => a.map((row) => row.join(",")).join(";");
const format = (v: number[]) => v.map((x) => x.toFixed(3)).join(", ");
const dot = (a: number[], b: number[]) =>
  a.reduce((sum, x, i) => sum + x * b[i], 0);
function parse(row: string) {
  return row.split(",").map((x) => {
    if (!x.trim() || !Number.isFinite(Number(x)))
      throw Error("数値を入力してください");
    return Number(x);
  });
}

function History({ steps, h }: { steps: Step[]; h: Matrix }) {
  const [axis, setAxis] = useState(0);
  const n = steps[0].filtered_state.length;
  const observation = axis >= n;
  const j = axis - n;
  const points = steps.map((s) => {
    const project = (x: number[]) => (observation ? dot(h[j], x) : x[axis]);
    const variance = observation
      ? dot(
          h[j],
          s.filtered_covariance.map((row) => dot(row, h[j])),
        )
      : s.filtered_covariance[axis][axis];
    const estimate = project(s.filtered_state);
    const sigma = Math.sqrt(Math.max(variance, 0));
    return {
      estimate,
      prediction: project(s.predicted_state),
      measured: s.z[j],
      low: estimate - sigma,
      high: estimate + sigma,
    };
  });
  const values = points.flatMap((p) => [
    p.low,
    p.high,
    p.prediction,
    ...(observation ? [p.measured] : []),
  ]);
  const min = Math.min(...values),
    max = Math.max(...values);
  const x = (i: number) => 65 + (600 * i) / Math.max(1, points.length - 1);
  const y = (v: number) => 208 - (185 * (v - min)) / (max - min || 1);
  const line = (key: keyof (typeof points)[number]) =>
    points.map((p, i) => x(i) + "," + y(p[key]));
  const latest = steps[steps.length - 1];
  return (
    <Stack gap="md">
      <Select
        aria-label="表示成分"
        value={axis}
        onChange={(e) => setAxis(Number(e.target.value))}
        options={Array.from({ length: n + h.length }, (_, i) => ({
          value: i,
          label: i < n ? "状態 x" + (i + 1) : "観測 z" + (i - n + 1),
        }))}
      />
      <Text>
        橙は予測、青は補正後、帯は補正後の推定値 ±1σ です。
        {observation && "黒丸は観測値です。帯には観測雑音を含みません。"}
      </Text>
      <svg viewBox="0 0 700 245" role="img" aria-label="予測と補正の推移">
        {[min, max].map((v, i) => (
          <g key={i}>
            <text x="2" y={y(v)} fontSize="12" fill="currentColor">
              {v.toPrecision(3)}
            </text>
            <path
              d={"M60 " + y(v) + "H680"}
              stroke="currentColor"
              opacity=".2"
            />
          </g>
        ))}
        <polygon
          points={[...line("high"), ...line("low").reverse()].join(" ")}
          fill="#3b82f6"
          opacity=".17"
        />
        {(
          [
            "prediction",
            "estimate",
            ...(observation ? ["measured" as const] : []),
          ] as const
        ).map((key, k) => (
          <g key={key} color={["#e68a19", "#3182ef", "currentColor"][k]}>
            {k < 2 && (
              <polyline
                points={line(key).join(" ")}
                fill="none"
                stroke="currentColor"
                strokeWidth="2.5"
              />
            )}
            {points.map((p, i) => (
              <circle
                key={i}
                cx={x(i)}
                cy={y(p[key])}
                r="4"
                fill="currentColor"
              >
                <title>
                  {i + 1} 回目 {p[key]}
                </title>
              </circle>
            ))}
          </g>
        ))}
        <text x="60" y="235" fill="currentColor">
          1
        </text>
        <text x="665" y="235" textAnchor="end" fill="currentColor">
          {points.length} 回目
        </text>
      </svg>
      <Text>
        補正後 {format(latest.filtered_state)} ゲイン
        {latest.kalman_gain.map(format).join(" / ")}
      </Text>
      <View className="overflow-x-auto">
        <table className="w-full text-sm text-left whitespace-nowrap">
          <thead>
            <tr>
              {["回", "観測", "予測", "残差", "補正後", "行列"].map((t) => (
                <th key={t}>{t}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {steps.map((s, i) => (
              <tr key={i} className="border-t">
                <td>{i + 1}</td>
                {[s.z, s.predicted_state, s.innovation, s.filtered_state].map(
                  (v, k) => (
                    <td key={k} className="py-2 pr-4">
                      {format(v)}
                    </td>
                  ),
                )}
                <td>
                  <details>
                    <summary>詳細</summary>
                    {Object.entries({
                      "予測 P": s.predicted_covariance,
                      "残差 S": s.innovation_covariance,
                      "ゲイン K": s.kalman_gain,
                      "補正 P": s.filtered_covariance,
                    }).map(([name, m]) => (
                      <Stack gap="sm" key={name}>
                        <Text>{name}</Text>
                        {m.map((row, r) => (
                          <Text key={r}>{format(row)}</Text>
                        ))}
                      </Stack>
                    ))}
                  </details>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </View>
    </Stack>
  );
}

export default function KalmanPage() {
  const [inputs, setInputs] = useState(defaults);
  const [steps, setSteps] = useState<Step[]>([]);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const rows = inputs[6].split(";");
  function reset() {
    setSteps([]);
    setError("");
  }
  async function advance(all: boolean) {
    setBusy(true);
    try {
      if (rows.length > 1000)
        throw Error("観測列は1000行以内で指定してください");
      inputs.forEach((value) => value.split(";").forEach(parse));
      await ensureClientSdkReady();
      const [x, p, f, h, q, r] = inputs;
      const next = [...steps];
      for (const row of rows.slice(
        steps.length,
        all ? undefined : steps.length + 1,
      )) {
        const prev = next.at(-1);
        const raw = runKalmanFilterStep(
          prev ? prev.filtered_state.join(",") : x,
          prev ? csv(prev.filtered_covariance) : p,
          f,
          h,
          q,
          r,
          row,
        );
        if (raw.includes("null")) throw Error("数値が発散しました");
        next.push({ ...JSON.parse(raw), z: parse(row) });
      }
      setSteps(next);
      setError("");
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  return (
    <Page
      title="カルマンフィルタ"
      leading={<AppMenu />}
      actions={<ThemeSwitcher />}
    >
      <Stack gap="lg" className="max-w-5xl mx-auto">
        <Text>
          状態を予測し、観測とのずれをゲイン K に応じて補正します。R
          を大きくすると観測への追従がどう変わるか試せます。
        </Text>
        <Text>
          行列は列をカンマ、行をセミコロンで区切ります。観測列は1行が1回の観測です。
        </Text>
        <View className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {labels.map((name, i) => (
            <Stack
              key={name}
              gap="sm"
              className={i === 6 ? "col-span-full" : ""}
            >
              <Text>{name}</Text>
              <Input
                aria-label={name}
                value={inputs[i]}
                disabled={busy}
                onChange={(e) => {
                  reset();
                  setInputs(
                    inputs.map((s, j) => (i === j ? e.target.value : s)),
                  );
                }}
              />
            </Stack>
          ))}
        </View>
        <View className="flex flex-wrap gap-3 items-center">
          <Button
            disabled={busy || steps.length === rows.length}
            onClick={() => advance(false)}
          >
            1ステップ
          </Button>
          <Button
            disabled={busy || steps.length === rows.length}
            onClick={() => advance(true)}
          >
            最後まで
          </Button>
          <Button disabled={busy} onClick={reset}>
            リセット
          </Button>
          <Text>
            {steps.length} / {rows.length} 回
          </Text>
        </View>
        {error && <Text>{error}</Text>}
        {steps.length > 0 && (
          <History steps={steps} h={inputs[3].split(";").map(parse)} />
        )}
      </Stack>
    </Page>
  );
}
