import { KalmanStep, type KalmanStepResultDto } from "@my-project/client-sdk";
import { ensureClientSdkReady } from "../../../shared/wasm/ensureClientSdkReady";

export type Step = KalmanStepResultDto & { z: number[] };

export function parseRow(row: string) {
  return row.split(",").map((x) => {
    if (!x.trim() || !Number.isFinite(Number(x)))
      throw Error("数値を入力してください");
    return Number(x);
  });
}

const matrix = (text: string) => text.split(";").map(parseRow);

export async function advanceKalman(
  inputs: readonly string[],
  steps: readonly Step[],
  all: boolean,
): Promise<Step[]> {
  const [x, p, f, h, q, r, observations] = inputs;
  const rows = observations.split(";");
  if (rows.length > 1000) throw Error("観測列は1000行以内で指定してください");
  const state = parseRow(x);
  const covariance = matrix(p);
  const model = { f: matrix(f), h: matrix(h), q: matrix(q), r: matrix(r) };
  const values = rows.map(parseRow);
  await ensureClientSdkReady();
  const next = [...steps];
  for (const observation of values.slice(steps.length, all ? undefined : steps.length + 1)) {
    const prev = next.at(-1);
    const result = KalmanStep.fromDto({
      ...model,
      state: prev?.filtered_state ?? state,
      covariance: prev?.filtered_covariance ?? covariance,
      observation,
    }).advance();
    if (!Object.values(result).flat(2).every(Number.isFinite)) {
      throw Error("数値が発散しました");
    }
    next.push({ ...result, z: observation });
  }
  return next;
}
