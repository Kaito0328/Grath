import { ltiFrequencyResponse } from "@my-project/client-sdk";

export const presets = [
  { name: "一次ローパス", definitions: "G=1|1,1", expression: "G" },
  { name: "一次ハイパス", definitions: "G=0,1|1,1", expression: "G" },
  { name: "二次共振", definitions: "G=1|1,0.2,1", expression: "G" },
  { name: "積分器", definitions: "G=1|0,1", expression: "G" },
  { name: "不安定系", definitions: "G=1|-1,1", expression: "G" },
  {
    name: "安定余裕の例",
    definitions: "G=1|0,1,2,1\nH=1",
    expression: "feedback(G,H)",
  },
  { name: "複数交差", definitions: "G=0.5|1,0.2,1", expression: "G" },
  { name: "負帰還", definitions: "G=1|1,1\nH=1", expression: "feedback(G,H)" },
];
export type Settings = {
  definitions: string;
  expression: string;
  low: string;
  high: string;
};

export function analyze({ definitions, expression, low, high }: Settings) {
  const start = Number(low),
    end = Number(high);
  if (!(start > 0 && end > start && Number.isFinite(end)))
    throw Error("角周波数は 0 < 下限 < 上限 となるように入力してください。");
  const omega = Float64Array.from({ length: 401 }, (_, i) =>
    i === 0
      ? start
      : i === 400
        ? end
        : 10 **
          (Math.log10(start) +
            ((Math.log10(end) - Math.log10(start)) * i) / 400),
  );
  const response = ltiFrequencyResponse(expression, definitions, omega);
  return polarResponse(omega, response);
}

export function polarResponse(omega: Float64Array, response: Float64Array) {
  let previous = NaN;
  const points = Array.from(omega, (w, i) => {
    const re = response[2 * i],
      im = response[2 * i + 1];
    const amplitude = Math.hypot(re, im);
    let phase = amplitude === 0 ? NaN : (Math.atan2(im, re) * 180) / Math.PI;
    if (Number.isFinite(previous))
      phase += 360 * Math.round((previous - phase) / 360);
    previous = phase;
    return { w, re, im, amplitude, phase, gain: 20 * Math.log10(amplitude) };
  });
  return points;
}
