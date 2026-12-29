import { ltiDiscreteResponse, ltiTimeResponse } from "@my-project/client-sdk";
import { analyze, polarResponse, type Settings } from "./response";

type Pair = [number, number];
export type Sampled = {
  a: number[];
  b: number[];
  poles: Pair[];
  frequency: (Pair | null)[];
  step: (number | null)[];
};

export const steps = 40;
export const stride = 10;

export function compareSamples(system: Settings, period: number) {
  const nyquist = Math.PI / period;
  const high = Math.min(nyquist, Number(system.high));
  if (!(period > 0 && Number.isFinite(period) && Number.isFinite(nyquist)))
    throw Error("サンプリング周期には正の数を入力してください。");
  if (Number(system.low) >= nyquist)
    throw Error(
      "下限がナイキスト角周波数以上です。下限か周期を小さくしてください。",
    );
  const continuous = analyze({ ...system, high: String(high) });
  const omega = Float64Array.from(continuous, (p) => p.w);
  const { expression, definitions } = system;
  const { zoh, tustin }: { zoh: Sampled; tustin: Sampled } = JSON.parse(
    ltiDiscreteResponse(expression, definitions, period, omega, steps + 1),
  );
  function frequency(data: Sampled) {
    return polarResponse(
      omega,
      Float64Array.from(data.frequency.flatMap((pair) => pair ?? [NaN, NaN])),
    );
  }

  const curves = [continuous, frequency(zoh), frequency(tustin)];
  const count = steps * stride + 1;
  let stepSeries: number[][] = [];
  let stepError = "";
  try {
    const dense = ltiTimeResponse(
      expression,
      definitions,
      period * steps,
      count,
    );
    stepSeries = [
      Array.from({ length: count }, (_, i) => dense[2 * i + 1]),
      ...[zoh, tustin].map((model) =>
        Array.from(
          { length: count },
          (_, i) => model.step[Math.floor(i / stride)] ?? NaN,
        ),
      ),
    ];
    if (stepSeries.some((values) => values.some((v) => !Number.isFinite(v))))
      stepError = "発散した区間の値は表示できません。";
  } catch (e) {
    stepError = String(e);
  }
  return { zoh, tustin, curves, stepSeries, stepError, nyquist, high };
}
