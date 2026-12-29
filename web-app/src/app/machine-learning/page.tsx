"use client";

import { useEffect, useRef, useState } from "react";
import { Page } from "../../design/layouts/Page";
import { AppMenu } from "../../shared/nav/AppMenu";
import { ThemeSwitcher } from "../../design/features/ThemeSwitcher";
import { Stack } from "../../design/primitives/Stack";
import { View } from "../../design/primitives/View";
import { Text } from "../../design/baseComponents/Text";
import { Button } from "../../design/baseComponents/Button";
import { ensureClientSdkReady } from "../../shared/wasm/ensureClientSdkReady";
import {
  initialize,
  train,
  predict,
  evaluate,
  loadDigits,
  type Data,
  type Model,
} from "./model";
import { DigitPad } from "./DigitPad";

function rings(): Data {
  const x = new Float64Array(240),
    y = new Float64Array(120);
  for (let i = 0; i < 120; i++) {
    y[i] = i % 2;
    const r = 0.32 + 0.46 * y[i] + 0.1 * Math.cos(i * 4);
    x[i * 2] = r * Math.cos(i * 2.4);
    x[i * 2 + 1] = r * Math.sin(i * 2.4);
  }
  return { x, y };
}

const grid = Float64Array.from(
  { length: 2 * 80 * 80 },
  (_, i) =>
    ((i % 2 ? Math.floor(i / 160) : Math.floor(i / 2) % 80) + 0.5) / 40 - 1,
);

function Boundary({
  model,
  data,
  add,
}: {
  model: Model;
  data: Data;
  add: (x: number, y: number) => void;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const ctx = canvas.current!.getContext("2d")!;
    const probs = predict(model, grid);
    for (let i = 0; i < 6400; i++) {
      const p = probs[i * 2 + 1];
      ctx.fillStyle = "hsl(" + (210 - 185 * p) + " 75% 85%)";
      ctx.fillRect((i % 80) * 5, Math.floor(i / 80) * 5, 5, 5);
    }
    data.y.forEach((label, i) => {
      ctx.fillStyle = label ? "#c2410c" : "#1d4ed8";
      ctx.strokeStyle = "white";
      ctx.beginPath();
      ctx.arc(
        200 + 200 * data.x[i * 2],
        200 + 200 * data.x[i * 2 + 1],
        4,
        0,
        Math.PI * 2,
      );
      ctx.fill();
      ctx.stroke();
    });
  }, [model, data]);
  return (
    <canvas
      ref={canvas}
      width={400}
      height={400}
      aria-label="分類境界"
      className="rounded-xl max-w-full cursor-crosshair"
      onClick={(e) => {
        const r = e.currentTarget.getBoundingClientRect();
        add(
          (2 * (e.clientX - r.left)) / r.width - 1,
          (2 * (e.clientY - r.top)) / r.height - 1,
        );
      }}
    />
  );
}

function Lab({ digits }: { digits: boolean }) {
  const [model, setModel] = useState(() => initialize(digits));
  const [sets, setSets] = useState<{ training: Data; test: Data }>();
  const [history, setHistory] = useState<ReturnType<typeof evaluate>[]>([]);
  const [running, setRunning] = useState(false);
  const [label, setLabel] = useState(0);
  const [error, setError] = useState("");
  const limit = digits ? 10 : 60;
  useEffect(() => {
    let active = true;
    async function setup() {
      await ensureClientSdkReady();
      const sample = rings();
      const [training, test] = digits
        ? await Promise.all([loadDigits("train"), loadDigits("t10k")])
        : [sample, sample];
      if (active) {
        setSets({ training, test });
        setHistory([evaluate(initialize(digits), test)]);
      }
    }
    setup().catch((e) => {
      if (active) setError(String(e));
    });
    return () => {
      active = false;
    };
  }, [digits]);

  function advance() {
    if (!sets || model.epoch >= limit) return;
    try {
      const next = train(model, sets.training);
      const metrics = evaluate(next, sets.test);
      setModel(next);
      setHistory((h) => [...h, metrics]);
      if (next.epoch === limit) setRunning(false);
    } catch (e) {
      setError(String(e));
      setRunning(false);
    }
  }
  useEffect(() => {
    if (!running) return;
    const id = window.setTimeout(advance, 40);
    return () => window.clearTimeout(id);
  });

  function reset(data?: Data) {
    if (!sets) return;
    setRunning(false);
    setError("");
    const initial = initialize(digits);
    setModel(initial);
    if (data) setSets({ training: data, test: data });
    setHistory([evaluate(initial, data ?? sets.test)]);
  }
  const current = history.at(-1);
  if (!sets || !current)
    return <Text>{error || "データを読み込んでいます"}</Text>;
  return (
    <View className="grid gap-8 lg:grid-cols-2">
      <Stack gap="md">
        <Text>
          {digits
            ? "MNIST 6,000件で学習し、別の1,000件で評価します。入力は14×14画素です。"
            : "背景色は各位置での予測です。色を選んで点を追加すると、更新したデータで最初から学習できます。"}
        </Text>
        <Text>隠れ層 {model.h} ユニット · tanh · 確率的勾配降下法</Text>
        <Text>
          {model.epoch} / {limit} 周 
          {running
            ? "学習中"
            : model.epoch === limit
              ? "学習完了"
              : model.epoch
                ? "一時停止中"
                : "学習前"}
        </Text>
        <View className="flex gap-2 flex-wrap">
          <Button
            disabled={model.epoch === limit}
            onClick={() => setRunning(!running)}
          >
            {running ? "一時停止" : model.epoch ? "再開" : "学習開始"}
          </Button>
          <Button disabled={running || model.epoch === limit} onClick={advance}>
            1周進める
          </Button>
          <Button onClick={() => reset()}>初期化</Button>
        </View>
        {error && <Text>{error}</Text>}
        <Text>
          {digits ? "テスト" : "学習データの"}正解率 
          {history[0].accuracy.toFixed(1)}% → {current.accuracy.toFixed(1)}%
        </Text>
        <Text>
          交差エントロピー損失 {history[0].loss.toFixed(3)} →{" "}
          {current.loss.toFixed(3)}
        </Text>
        <svg viewBox="0 0 420 140" role="img" aria-label="正解率の推移">
          {[0, 50, 100].map((a) => (
            <g key={a}>
              <text x="0" y={116 - a} fontSize="12" fill="currentColor">
                {a}%
              </text>
              <path
                d={"M40 " + (112 - a) + "H410"}
                stroke="currentColor"
                opacity=".2"
              />
            </g>
          ))}
          <polyline
            points={history
              .map((m, i) => 40 + (370 * i) / limit + "," + (112 - m.accuracy))
              .join(" ")}
            stroke="#0d9488"
            strokeWidth="3"
            fill="none"
          />
          <text x="40" y="136" fill="currentColor" fontSize="12">
            学習前
          </text>
          <text
            x="410"
            y="136"
            textAnchor="end"
            fill="currentColor"
            fontSize="12"
          >
            {limit} 周
          </text>
        </svg>
        {digits && (
          <Text>
            2 を 8 と誤分類 {current.twoAsEight} 件 ／ 8 を 2 と誤分類 
            {current.eightAsTwo} 件
          </Text>
        )}
      </Stack>
      {digits ? (
        <DigitPad model={model} />
      ) : (
        <Stack gap="md">
          <Stack direction="row">
            <Button disabled={running || !label} onClick={() => setLabel(0)}>
              青を追加
            </Button>
            <Button disabled={running || !!label} onClick={() => setLabel(1)}>
              橙を追加
            </Button>
            <Button disabled={running} onClick={() => reset(rings())}>
              点を戻す
            </Button>
          </Stack>
          <Boundary
            model={model}
            data={sets.training}
            add={(x, y) => {
              if (!running)
                reset({
                  x: Float64Array.from([...sets.training.x, x, y]),
                  y: Float64Array.from([...sets.training.y, label]),
                });
            }}
          />
        </Stack>
      )}
    </View>
  );
}

export default function LearningPage() {
  const [digits, setDigits] = useState(false);
  return (
    <Page title="機械学習" leading={<AppMenu />} actions={<ThemeSwitcher />}>
      <Stack gap="lg">
        <Stack direction="row">
          <Button disabled={!digits} onClick={() => setDigits(false)}>
            2次元分類
          </Button>
          <Button disabled={digits} onClick={() => setDigits(true)}>
            手書き数字 MNIST
          </Button>
        </Stack>
        <Text>
          ブラウザ内で学習します。分類の切り替えでモデルは初期化されます。
        </Text>
        <Lab key={String(digits)} digits={digits} />
      </Stack>
    </Page>
  );
}
