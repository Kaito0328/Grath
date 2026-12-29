import { useMemo, useState } from "react";
import { ltiPoleZeroMap, ltiTimeResponse } from "@my-project/client-sdk";
import { Stack } from "../../design/primitives/Stack";
import { View } from "../../design/primitives/View";
import { Comparison } from "./Comparison";
import { Text } from "../../design/baseComponents/Text";
import { Input } from "../../design/baseComponents/Input";
import { Slider } from "../../design/baseComponents/Slider";
import { format, ResponsePlot } from "./ResponsePlot";
import type { Settings } from "./response";

type System = Pick<Settings, "expression" | "definitions">;
const intervals = 400;

function sample({ expression, definitions }: System, duration: number) {
  try {
    if (!(duration > 0 && Number.isFinite(duration)))
      return "表示時間は正の数で指定してください。";
    const data = ltiTimeResponse(
      expression,
      definitions,
      duration,
      intervals + 1,
    );
    return {
      direct: data[0],
      step: Array.from({ length: intervals + 1 }, (_, i) => data[1 + 2 * i]),
      impulse: Array.from({ length: intervals + 1 }, (_, i) => data[2 + 2 * i]),
    };
  } catch (e) {
    return String(e);
  }
}

export function TimeDomain({
  expression,
  definitions,
  reference,
  seconds,
  setSeconds,
}: System & {
  reference?: System;
  seconds: string;
  setSeconds: (value: string) => void;
}) {
  const [index, setIndex] = useState(40);
  const duration = Number(seconds);
  const result = useMemo(
    () => sample({ expression, definitions }, duration),
    [expression, definitions, duration],
  );
  const ticks = [0, 1, 2, 3, 4].map((i) => format((duration * i) / 4));
  const compared = useMemo(
    () => (reference ? sample(reference, duration) : undefined),
    [reference, duration],
  );
  const base = typeof compared === "string" ? undefined : compared;
  const shared = { ticks, cursor: index, select: setIndex, comparison: !!base };
  return (
    <Stack gap="md">
      <View className="flex items-center gap-3 flex-wrap">
        <Text className="text-lg font-bold">時間応答</Text>
        <Text>表示時間 [秒]</Text>
        <Input
          aria-label="表示時間"
          type="number"
          min="0"
          step="any"
          className="max-w-28"
          value={seconds}
          onChange={(e) => setSeconds(e.target.value)}
        />
      </View>
      {typeof result === "string" ? (
        <Text role="alert">{result}</Text>
      ) : (
        <>
          <Text>
            初期状態をゼロとし、入力を 0 から 1 に切り替えたときと、面積 1
            のインパルスを加えたときの出力を比較します。
          </Text>
          {typeof compared === "string" && (
            <Text role="alert">
              基準の時間応答を計算できませんでした {compared}
            </Text>
          )}
          <View className="grid gap-4 xl:grid-cols-2">
            <ResponsePlot
              title="単位ステップ応答 · t [秒]"
              series={base ? [result.step, base.step] : [result.step]}
              {...shared}
            />
            <ResponsePlot
              title="インパルス応答の連続成分 · t [秒]"
              series={base ? [result.impulse, base.impulse] : [result.impulse]}
              {...shared}
            />
          </View>
          {result.direct !== 0 && (
            <Text>
              時刻 0 には直接項 {format(result.direct)} δ(t)
              も含まれます。グラフにはこの瞬間的な成分を除いた波形を表示しています。
            </Text>
          )}
          <View
            className="flex flex-wrap gap-4 rounded-xl bg-teal-500/10 p-4 font-mono"
            aria-live="polite"
          >
            <Text>t = {format((duration * index) / intervals)} 秒</Text>
            <Text>ステップ {format(result.step[index])}</Text>
            <Text>インパルス {format(result.impulse[index])}</Text>
          </View>
          {base && (
            <Comparison
              rows={[
                ["ステップ", result.step[index], base.step[index], ""],
                ["インパルス", result.impulse[index], base.impulse[index], ""],
                ["直接項", result.direct, base.direct, "δ(t)"],
              ]}
            />
          )}
          <Slider
            label="時刻を選択"
            aria-label="時刻を選択"
            min={0}
            max={intervals}
            value={index}
            showValue={false}
            endpointLabels={["0 秒", format(duration) + " 秒"]}
            aria-valuetext={format((duration * index) / intervals) + " 秒"}
            onChange={setIndex}
          />
        </>
      )}
    </Stack>
  );
}

function roots({ expression, definitions }: System) {
  try {
    const data = ltiPoleZeroMap(expression, definitions);
    return Array.from({ length: (data.length - 1) / 2 }, (_, i) => ({
      pole: i < data[0],
      re: data[2 * i + 1],
      im: data[2 * i + 2],
    }));
  } catch (e) {
    return String(e);
  }
}

export function PoleZeroMap({ expression, definitions }: System) {
  const points = useMemo(
    () => roots({ expression, definitions }),
    [expression, definitions],
  );
  if (typeof points === "string")
    return <Text>極零点を計算できませんでした {points}</Text>;
  const bound =
    Math.max(...points.map((p) => Math.max(Math.abs(p.re), Math.abs(p.im)))) ||
    1;
  const scale = (v: number) => (v / bound) * 126;
  const poles = points.filter((p) => p.pole);
  const message = poles.some((p) => p.re > 1e-9)
    ? "右半平面に極があり、発散するモードがあります。"
    : poles.some((p) => Math.abs(p.re) <= 1e-9)
      ? "虚軸上またはその近くに極があり、減衰しない可能性があります。"
      : poles.length
        ? "極はすべて左半平面にあり、各モードは時間とともに減衰します。"
        : "有限の極はありません。";
  return (
    <Stack gap="md">
      <Text className="text-lg font-bold">極零点配置 · s 平面</Text>
      <View className="grid md:grid-cols-2 gap-5 items-center">
        <svg
          viewBox="0 0 376 340"
          role="img"
          aria-label="極と零点の複素平面"
          className="w-full max-w-sm mx-auto"
        >
          <rect
            x="48"
            y="12"
            width="144"
            height="288"
            fill="#0d9488"
            opacity=".08"
          />
          <rect
            x="192"
            y="12"
            width="144"
            height="288"
            fill="#f97316"
            opacity=".06"
          />
          {[-1, -0.5, 0.5, 1].map((t) => (
            <g key={t} fill="currentColor" fontSize="11" textAnchor="middle">
              <path
                d={
                  "M" +
                  (192 + t * 126) +
                  " 12v288 M48 " +
                  (156 - t * 126) +
                  "h288"
                }
                stroke="currentColor"
                opacity=".15"
              />
              <text x={192 + t * 126} y="317">
                {format(bound * t)}
              </text>
              <text x="24" y={160 - t * 126}>
                {format(bound * t)}
              </text>
            </g>
          ))}
          <path
            d="M48 156H336 M192 12V300"
            stroke="currentColor"
            opacity=".7"
          />
          <text x="340" y="160" fill="currentColor" fontSize="12">
            Re
          </text>
          <text x="201" y="18" fill="currentColor" fontSize="12">
            Im
          </text>
          {points.map(({ pole, re, im }, i) => (
            <g
              key={i}
              transform={
                "translate(" + (192 + scale(re)) + " " + (156 - scale(im)) + ")"
              }
              strokeWidth="2.5"
            >
              <title>
                {pole ? "極" : "零点"} ({format(re)}, {format(im)})
              </title>
              {pole ? (
                <path d="M-5 -5L5 5M-5 5L5 -5" stroke="#ea580c" />
              ) : (
                <circle r="8" fill="none" stroke="#0d9488" />
              )}
            </g>
          ))}
        </svg>
        <Stack gap="md">
          <Text>{message}</Text>
          <Text>
            極の実部は減衰や増幅の速さを、虚部の絶対値は振動の角周波数を表します。
          </Text>
          {[true, false].map((pole) => {
            const list = points.filter((p) => p.pole === pole);
            return (
              <Stack key={String(pole)} gap="sm">
                <Text className={pole ? "text-orange-600" : "text-teal-600"}>
                  {pole ? "× 極" : "○ 零点"} ({list.length})
                </Text>
                <Text className="font-mono break-words">
                  {list
                    .map(
                      (p) =>
                        format(p.re) +
                        (p.im === 0
                          ? ""
                          : (p.im < 0 ? " − " : " + ") +
                            format(Math.abs(p.im)) +
                            "j"),
                    )
                    .join(" , ") || "なし"}
                </Text>
              </Stack>
            );
          })}
          <Text>
            分母と分子の根を表示しています。極と零点が重なると相殺される場合があります。
          </Text>
        </Stack>
      </View>
    </Stack>
  );
}
