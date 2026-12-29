import { predictClasses, trainEpoch } from "@my-project/client-sdk";

export type Data = { x: Float64Array; y: Float64Array };
export type Model = {
  w: Float64Array;
  d: number;
  h: number;
  c: number;
  epoch: number;
};

export async function loadDigits(split: "train" | "t10k"): Promise<Data> {
  const response = await fetch("/mnist/" + split + ".bin");
  const bytes = new Uint8Array(await response.arrayBuffer());
  const n = split === "train" ? 6000 : 1000;
  if (!response.ok || bytes.length !== n * 197)
    throw Error("MNIST の読み込みに失敗しました");
  const x = new Float64Array(n * 196),
    y = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    y[i] = bytes[197 * i];
    for (let j = 0; j < 196; j++) x[i * 196 + j] = bytes[i * 197 + j + 1] / 255;
  }
  return { x, y };
}

export function initialize(digits: boolean): Model {
  const [d, h, c] = digits ? [196, 32, 10] : [2, 12, 2];
  let seed = 1234;
  const w = Float64Array.from({ length: (d + 1) * h + (h + 1) * c }, (_, i) => {
    seed = (Math.imul(1664525, seed) + 1013904223) >>> 0;
    const scale = Math.sqrt(6 / (h + (i < (d + 1) * h ? d : c)));
    return (seed / 2147483648 - 1) * scale;
  });
  return { w, d, h, c, epoch: 0 };
}

export function train(m: Model, { x, y }: Data): Model {
  const { w, d, h, c, epoch } = m;
  const rate = (c === 2 ? 0.05 : 0.025) / (1 + epoch * 0.12);
  return { ...m, epoch: epoch + 1, w: trainEpoch(w, x, y, d, h, c, rate) };
}

export function predict(m: Model, x: Float64Array) {
  return predictClasses(m.w, x, m.d, m.h, m.c);
}

export function evaluate(m: Model, { x, y }: Data) {
  const scores = predict(m, x);
  let correct = 0,
    loss = 0,
    twoAsEight = 0,
    eightAsTwo = 0;
  y.forEach((target, i) => {
    const row = scores.subarray(i * m.c, (i + 1) * m.c);
    const best = row.indexOf(Math.max(...row));
    if (best === target) correct++;
    if (target === 2 && best === 8) twoAsEight++;
    if (target === 8 && best === 2) eightAsTwo++;
    loss -= Math.log(Math.max(1e-15, row[target]));
  });
  return {
    accuracy: (100 * correct) / y.length,
    loss: loss / y.length,
    twoAsEight,
    eightAsTwo,
  };
}
