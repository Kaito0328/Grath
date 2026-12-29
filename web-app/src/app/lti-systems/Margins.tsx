import { useMemo } from "react";
import { ltiStabilityMargins } from "@my-project/client-sdk";
import { Stack } from "../../design/primitives/Stack";
import { View } from "../../design/primitives/View";
import { Text } from "../../design/baseComponents/Text";
import { polynomial } from "../../features/lti-systems/diagram";
import { analyze, type Settings } from "./response";
import { format, ResponsePlot, type Marker } from "./ResponsePlot";

type Crossing = [frequency: number, margin: number];
type Report = {
  feedback: boolean;
  numerator: number[];
  denominator: number[];
  gain_crossings: Crossing[];
  phase_crossings: Crossing[];
  unity: boolean;
  real_axis: boolean;
};

const pmColor = "#7c3aed";
const gmColor = "#ea580c";

function inspect(system: Settings) {
  const { expression, definitions, low, high } = system;
  try {
    const report: Report = JSON.parse(
      ltiStabilityMargins(expression, definitions, Number(low), Number(high)),
    );
    const num = report.numerator.join(","),
      den = report.denominator.join(",");
    const formula =
      "L(s) = (" + polynomial(num) + ") / (" + polynomial(den) + ")";
    const points = analyze({
      expression: "L",
      definitions: "L=" + num + "|" + den,
      low,
      high,
    });
    const ticks = [0, 100, 200, 300, 400].map((i) => format(points[i].w));
    const gain: Marker[] = [],
      phase: Marker[] = [];
    const targets = new Set<number>([-180]);
    function position(w: number) {
      return (
        (400 * (Math.log(w) - Math.log(Number(low)))) /
        (Math.log(Number(high)) - Math.log(Number(low)))
      );
    }
    for (const [w, pm] of report.gain_crossings) {
      const index = position(w);
      const near = points[Math.round(index)].phase;
      const target =
        -180 +
        360 *
          Math.round(((Number.isFinite(near) ? near : -180) - pm + 180) / 360);
      targets.add(target);
      const marker = {
        index,
        color: pmColor,
        label: format(w) + " rad/s · PM " + format(pm) + "°",
      };
      gain.push({ ...marker, value: 0 });
      phase.push({ ...marker, value: target + pm, target });
    }
    for (const [w, gm] of report.phase_crossings) {
      const index = position(w);
      const near = points[Math.round(index)].phase;
      const target =
        -180 +
        360 * Math.round(((Number.isFinite(near) ? near : -180) + 180) / 360);
      targets.add(target);
      const marker = {
        index,
        color: gmColor,
        label: format(w) + " rad/s · GM " + format(gm) + " dB",
      };
      phase.push({ ...marker, value: target });
      gain.push({ ...marker, value: -gm, target: 0 });
    }
    return {
      report,
      formula,
      ticks,
      points,
      gain,
      phase,
      targets: Array.from(targets),
    };
  } catch (e) {
    return String(e);
  }
}

function Crossings({
  rows,
  pm,
  continuous,
}: {
  rows: Crossing[];
  pm: boolean;
  continuous: boolean;
}) {
  return (
    <Stack gap="sm" className="rounded-xl border border-slate-400/30 p-4">
      <Text
        className={
          pm
            ? "font-bold text-violet-600 dark:text-violet-400"
            : "font-bold text-orange-600 dark:text-orange-400"
        }
      >
        {pm ? "位相余裕 PM" : "ゲイン余裕 GM"}
      </Text>
      <Text>
        {pm
          ? "ゲインが 0 dB になる角周波数"
          : "位相が −180° と等価になる角周波数"}
      </Text>
      {continuous ? (
        <Text>
          {pm
            ? "全域でゲインが 0 dB のため、交差点を特定できません。"
            : "負の実軸上に連続して重なるため、交差点を特定できません。"}
        </Text>
      ) : !rows.length ? (
        <Text>指定範囲内に交差点なし</Text>
      ) : (
        <>
          <Text>{rows.length} 件の交差点</Text>
          {rows.map(([w, value], i) => (
            <View
              key={i}
              className="flex flex-wrap justify-between gap-2 font-mono"
            >
              <Text>{format(w)} rad/s</Text>
              <Text className="font-semibold">
                {format(value)}
                {pm ? "°" : " dB"}
              </Text>
            </View>
          ))}
        </>
      )}
    </Stack>
  );
}

function ReportView({ system, plots }: { system: Settings; plots: boolean }) {
  const data = useMemo(() => inspect(system), [system]);
  if (typeof data === "string")
    return <Text role="alert">安定余裕を表示できませんでした {data}</Text>;
  const { report, points, ticks, gain, phase, targets, formula } = data;
  return (
    <Stack gap="md">
      <Text>
        {report.feedback
          ? "最外層の負帰還を開き、順方向と帰還経路の積を解析しています。"
          : "入力した式全体を開ループとし、単位負帰還を仮定しています。"}
      </Text>
      <Text className="font-mono break-all rounded-lg bg-teal-500/10 p-3">
        {formula}
      </Text>
      <View className="grid gap-4 md:grid-cols-2">
        <Crossings rows={report.gain_crossings} pm continuous={report.unity} />
        <Crossings
          rows={report.phase_crossings}
          pm={false}
          continuous={report.real_axis && points.some((p) => p.re < 0)}
        />
      </View>
      {plots && (
        <>
          <Text>
            紫は位相余裕、橙はゲイン余裕です。白抜きの点が交差点で、同じ周波数のもう一方のグラフに余裕を縦線で示します。
          </Text>
          <View className="grid gap-4 xl:grid-cols-2">
            <ResponsePlot
              title="開ループゲイン [dB] · ω [rad/s]"
              ticks={ticks}
              series={[points.map((p) => p.gain)]}
              markers={gain}
              guides={[0]}
            />
            <ResponsePlot
              title="開ループ位相 [°] · ω [rad/s]"
              ticks={ticks}
              series={[points.map((p) => p.phase)]}
              markers={phase}
              guides={targets}
            />
          </View>
        </>
      )}
    </Stack>
  );
}

export function Margins({
  system,
  reference,
}: {
  system: Settings;
  reference?: Settings;
}) {
  const baseline = useMemo(
    () =>
      reference
        ? { ...reference, low: system.low, high: system.high }
        : undefined,
    [reference, system],
  );
  return (
    <Stack gap="lg">
      <Text className="text-lg font-semibold">開ループの安定余裕</Text>
      <ReportView system={system} plots />
      {baseline && (
        <Stack gap="sm">
          <Text className="font-bold">比較基準の安定余裕</Text>
          <ReportView system={baseline} plots={false} />
        </Stack>
      )}
      <Text>
        位相余裕は最も近い −180° の等価線までの符号付き角度、ゲイン余裕は 0 dB
        までの符号付き差です。負の値や複数の交差点がある場合など、余裕だけで閉ループの安定性は判定できません。閉ループの式にして「時間応答・極零点」でも確認してください。
      </Text>
    </Stack>
  );
}
