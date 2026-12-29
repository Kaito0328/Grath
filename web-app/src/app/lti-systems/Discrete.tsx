import { useMemo, useState } from "react";
import { Button } from "../../design/baseComponents/Button";
import { Input } from "../../design/baseComponents/Input";
import { Slider } from "../../design/baseComponents/Slider";
import { Text } from "../../design/baseComponents/Text";
import { Stack } from "../../design/primitives/Stack";
import { View } from "../../design/primitives/View";
import { format, ResponsePlot } from "./ResponsePlot";
import { compareSamples, steps, stride, type Sampled } from "./sampling";
import type { Settings } from "./response";

const methods = ["連続系", "ZOH", "双一次変換"];
const colors = ["#64748b", "#0d9488", "#ea580c"];
function delayPolynomial(values: number[]) {
  return (
    values
      .map((value, i) => {
        if (!value) return "";
        const factor =
          i && Math.abs(value) === 1 ? "" : format(Math.abs(value));
        return (value < 0 ? "−" : "+") + factor + (i ? "z^−" + i : "");
      })
      .join("")
      .replace(/^\+/, "") || "0"
  );
}

function PoleDiagram({ zoh, tustin }: { zoh: Sampled; tustin: Sampled }) {
  const models = [zoh, tustin];
  const bound = Math.max(
    1,
    ...models.flatMap((m) => m.poles.map(([re, im]) => Math.hypot(re, im))),
  );
  const scale = 124 / bound;
  return (
    <Stack gap="md">
      <Text className="text-lg font-bold">離散伝達関数と極 · z 平面</Text>
      <View className="grid gap-4 md:grid-cols-2 items-center">
        <svg
          viewBox="0 0 348 318"
          role="img"
          aria-label="単位円と離散系の極"
          className="w-full max-w-sm mx-auto"
        >
          <g transform="translate(170 154)">
            <circle
              r={scale}
              fill="#0d9488"
              fillOpacity=".07"
              stroke="currentColor"
              strokeDasharray="5 4"
            />
            <path
              d="M-148 0 H148 M0 -142V142"
              stroke="currentColor"
              opacity=".4"
            />
            <g fill="currentColor" fontSize="12">
              <text x="151" y="4">
                Re
              </text>
              <text x="7" y="-135">
                Im
              </text>
              <text x={-scale} y="20" textAnchor="end">
                −1
              </text>
              <text x={scale} y="20">
                1
              </text>
            </g>
            {models.map((m, k) =>
              m.poles.map(([re, im], i) => (
                <g
                  key={k + "-" + i}
                  transform={
                    "translate(" + re * scale + " " + -im * scale + ")"
                  }
                  stroke={colors[k + 1]}
                  strokeWidth="2.6"
                  fill="none"
                >
                  <title>
                    {methods[k + 1]} ({format(re)}, {format(im)})
                  </title>
                  {k === 0 ? (
                    <circle r="8" />
                  ) : (
                    <path d="M-5 -5L5 5M-5 5L5 -5" />
                  )}
                </g>
              )),
            )}
          </g>
        </svg>
        <Stack gap="md">
          {models.map((model, k) => {
            const radius = Math.max(
              0,
              ...model.poles.map(([x, y]) => Math.hypot(x, y)),
            );
            const status = !model.poles.length
              ? "有限の極なし"
              : radius > 1 + 1e-9
                ? "単位円外の極あり"
                : radius >= 1 - 1e-9
                  ? "単位円上またはその近傍"
                  : "すべて単位円内";
            return (
              <Stack gap="sm" key={k}>
                <Text className="font-bold" style={{ color: colors[k + 1] }}>
                  {k ? "× 双一次変換" : "○ ZOH"} · {status}
                </Text>
                <Text className="font-mono break-all">
                  H(z) = ({delayPolynomial(model.b)}) / (
                  {delayPolynomial(model.a)})
                </Text>
                {model.poles.length > 0 && (
                  <Text className="font-mono break-words">
                    極{" "}
                    {model.poles
                      .map(
                        ([x, y]) =>
                          format(x) +
                          (y === 0
                            ? ""
                            : (y < 0 ? " − " : " + ") +
                              format(Math.abs(y)) +
                              "j"),
                      )
                      .join(", ")}{" "}
                    · 最大半径 {format(radius)}
                  </Text>
                )}
              </Stack>
            );
          })}
        </Stack>
      </View>
      <Text>
        z⁻¹ は 1
        サンプルの遅延です。単位円内の極に対応する成分は減衰し、外側では増幅します。変換前の極
        p は ZOH で exp(pT)、双一次変換で (1+pT/2)/(1−pT/2) に移ります。
      </Text>
    </Stack>
  );
}

function Plots({
  data,
  period,
}: {
  data: ReturnType<typeof compareSamples>;
  period: number;
}) {
  const [index, setIndex] = useState(200);
  const [step, setStep] = useState(4);
  const { curves, zoh, tustin, stepSeries, stepError } = data;
  const frequency = curves[0][index].w;
  const ticks = [0, 100, 200, 300, 400].map((i) => format(curves[0][i].w));
  const timeTicks = [0, 1, 2, 3, 4].map((i) =>
    format((period * steps * i) / 4),
  );
  const shared = { ticks, cursor: index, select: setIndex, comparison: true };
  return (
    <Stack gap="lg">
      <View className="flex flex-wrap gap-4">
        {methods.map((m, k) => (
          <Text key={m} style={{ color: colors[k] }} className="font-bold">
            {k === 2 ? "┄ " : "━ "}
            {m}
          </Text>
        ))}
      </View>
      <View className="grid gap-4 xl:grid-cols-2">
        <ResponsePlot
          title="ゲイン [dB] · ω [rad/s]"
          series={curves.map((c) => c.map((p) => p.gain))}
          {...shared}
        />
        <ResponsePlot
          title="位相 [°] · ω [rad/s]"
          series={curves.map((c) => c.map((p) => p.phase))}
          {...shared}
        />
      </View>
      <Slider
        label={
          "角周波数 " +
          format(frequency) +
          " rad/s · " +
          format(frequency * period) +
          " rad/sample"
        }
        aria-label="離散系の角周波数"
        aria-valuetext={format(frequency) + " rad/s"}
        value={index}
        onChange={setIndex}
        min={0}
        max={400}
        showValue={false}
        endpointLabels={[ticks[0], ticks[4]]}
      />
      <View className="grid gap-3 sm:grid-cols-3">
        {curves.map((curve, i) => {
          const p = curve[index];
          return (
            <Stack
              key={i}
              gap="sm"
              className="rounded-xl border border-slate-400/30 p-3"
            >
              <Text className="font-bold" style={{ color: colors[i] }}>
                {methods[i]}
              </Text>
              <Text className="font-mono">
                {p.gain === -Infinity ? "−∞" : format(p.gain)} dB ·{" "}
                {format(p.phase)}°
              </Text>
            </Stack>
          );
        })}
      </View>
      <Text>
        双一次変換では周波数が非線形に対応します。周期を長くすると、どの周波数から連続系との違いが目立つか確認できます。未定義の値は「—」で示します。
      </Text>
      {stepError && <Text role="alert">{stepError}</Text>}
      {!!stepSeries.length && (
        <>
          <ResponsePlot
            title="単位ステップ応答 · t [秒]"
            ticks={timeTicks}
            series={stepSeries}
            sampleStride={stride}
            comparison
            cursor={step * stride}
            select={(i) => setStep(Math.round(i / stride))}
          />
          <Slider
            label={"サンプル " + step + " · " + format(step * period) + " 秒"}
            aria-label="離散系のサンプル"
            min={0}
            max={steps}
            value={step}
            onChange={setStep}
            showValue={false}
            endpointLabels={["0 秒", format(period * steps) + " 秒"]}
          />
          <View
            aria-live="polite"
            className="flex flex-wrap gap-4 bg-teal-500/10 p-3 rounded-lg font-mono"
          >
            {stepSeries.map((s, i) => (
              <Text key={i}>
                {methods[i]} {format(s[step * stride])}
              </Text>
            ))}
          </View>
          <Text>
            点が離散系の出力で、次の点まで前の値を保持して描画しています。ZOH
            は入力を区間内で一定とするため、ステップ入力ではサンプル時刻の出力が連続系と一致します。
          </Text>
        </>
      )}
      <PoleDiagram zoh={zoh} tustin={tustin} />
    </Stack>
  );
}

export function Discrete({
  system,
  seconds,
  setSeconds,
}: {
  system: Settings;
  seconds: string;
  setSeconds: (value: string) => void;
}) {
  const period = Number(seconds);
  const data = useMemo(() => {
    try {
      return compareSamples(system, period);
    } catch (e) {
      return e instanceof Error ? e.message : String(e);
    }
  }, [system, period]);
  return (
    <Stack gap="lg">
      <Text className="font-bold text-lg">離散時間系の比較</Text>
      <Text>
        現在の伝達関数全体をゼロ次ホールド（ZOH）と双一次変換（Tustin）で離散化します。保存した比較基準はこの表示には使用しません。
      </Text>
      <View className="flex items-center gap-3 flex-wrap">
        <Text>サンプリング周期 T [秒]</Text>
        <Input
          type="number"
          min="0"
          step="any"
          aria-label="サンプリング周期"
          className="max-w-32"
          value={seconds}
          onChange={(e) => setSeconds(e.target.value)}
        />
        {["0.1", "0.5", "1", "2"].map((s) => (
          <Button
            key={s}
            size="sm"
            variant={Number(s) === period ? "solid" : "outline"}
            onClick={() => setSeconds(s)}
          >
            {s} 秒
          </Button>
        ))}
      </View>
      {typeof data === "string" ? (
        <Text role="alert">{data}</Text>
      ) : (
        <>
          <Text>
            サンプリング周波数 {format(1 / period)} Hz · ナイキスト周波数{" "}
            {format(0.5 / period)} Hz（{format(data.nyquist)} rad/s）
          </Text>
          {data.high < Number(system.high) && (
            <Text>
              表示上限をナイキスト角周波数 {format(data.high)} rad/s
              に制限しています。
            </Text>
          )}
          <Plots data={data} period={period} />
        </>
      )}
    </Stack>
  );
}
