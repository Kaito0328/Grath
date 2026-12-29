"use client";

import { useEffect, useState, useMemo } from "react";
import { ltiSystemsExpression } from "@my-project/client-sdk";
import { Comparison } from "./Comparison";
import { DiagramLibrary } from "../../features/lti-systems/DiagramLibrary";
import { DiagramEditor } from "../../features/lti-systems/DiagramEditor";
import {
  compile,
  initialDiagram,
  polynomial,
} from "../../features/lti-systems/diagram";
import { Page } from "../../design/layouts/Page";
import { ThemeSwitcher } from "../../design/features/ThemeSwitcher";
import { Stack } from "../../design/primitives/Stack";
import { View } from "../../design/primitives/View";
import { Button } from "../../design/baseComponents/Button";
import { Input } from "../../design/baseComponents/Input";
import { TextArea } from "../../design/baseComponents/TextArea";
import { Slider } from "../../design/baseComponents/Slider";
import { Text } from "../../design/baseComponents/Text";
import { LinkText } from "../../design/baseComponents/LinkText";
import { AppMenu } from "../../shared/nav/AppMenu";
import { ensureClientSdkReady } from "../../shared/wasm/ensureClientSdkReady";
import { Discrete } from "./Discrete";
import { Margins } from "./Margins";
import { TimeDomain, PoleZeroMap } from "./TimeDomain";
import { ResponsePlot, format } from "./ResponsePlot";
import { analyze, presets, type Settings } from "./response";

const initial = { ...presets[0], low: "0.01", high: "100" };
const angles = Array.from({ length: 321 }, (_, i) => (4 * Math.PI * i) / 320);

function Results({
  points,
  baseline,
}: {
  points: ReturnType<typeof analyze>;
  baseline?: ReturnType<typeof analyze>;
}) {
  const [index, setIndex] = useState(200);
  const p = points[index];
  const b = baseline?.[index];
  const ticks = [0, 100, 200, 300, 400].map((i) => format(points[i].w));
  const shared = { ticks, cursor: index, select: setIndex, comparison: !!b };
  return (
    <Stack gap="lg">
      <View
        className="grid grid-cols-2 sm:grid-cols-4 gap-4 rounded-xl bg-teal-500/10 p-4"
        aria-live="polite"
      >
        {[
          ["角周波数", format(p.w) + " rad/s"],
          ["振幅比", format(p.amplitude) + " 倍"],
          ["ゲイン", p.amplitude === 0 ? "−∞ dB" : format(p.gain) + " dB"],
          ["位相", p.amplitude === 0 ? "未定義" : format(p.phase) + "°"],
        ].map(([name, value]) => (
          <Stack gap="sm" key={name}>
            <Text className="text-sm">{name}</Text>
            <Text className="font-mono font-bold">{value}</Text>
          </Stack>
        ))}
      </View>
      {b && (
        <Comparison
          rows={[
            ["振幅比", p.amplitude, b.amplitude, ""],
            ["ゲイン", p.gain, b.gain, "[dB]"],
            ["位相", p.phase, b.phase, "[°]"],
          ]}
        />
      )}
      <Slider
        label="角周波数 ω を選択（対数目盛）"
        aria-label="角周波数を選択"
        min={0}
        max={400}
        value={index}
        showValue={false}
        endpointLabels={[ticks[0] + " rad/s", ticks[4] + " rad/s"]}
        onChange={setIndex}
        aria-valuetext={format(p.w) + " rad/s"}
      />
      <View className="grid gap-4 xl:grid-cols-2">
        <ResponsePlot
          title="ゲイン [dB] · ω [rad/s]"
          series={[
            points.map((p) => p.gain),
            ...(baseline ? [baseline.map((p) => p.gain)] : []),
          ]}
          {...shared}
        />
        <ResponsePlot
          title="位相 [°] · ω [rad/s]"
          series={[
            points.map((p) => p.phase),
            ...(baseline ? [baseline.map((p) => p.phase)] : []),
          ]}
          {...shared}
        />
      </View>
      <Text>
        グラフをクリックして周波数を選べます。ゲインが 0 dB
        なら振幅は同じで、位相が −90° なら出力は 1/4 周期遅れます。
      </Text>
      <View className="max-w-3xl w-full mx-auto">
        <ResponsePlot
          title="正弦波の入出力 · 時間 [周期]"
          ticks={["0", "0.5", "1", "1.5", "2"]}
          comparison={!!b}
          series={[
            angles.map(Math.sin),
            angles.map((t) => p.re * Math.sin(t) + p.im * Math.cos(t)),
            ...(b
              ? [angles.map((t) => b.re * Math.sin(t) + b.im * Math.cos(t))]
              : []),
          ]}
        />
        <View className="flex flex-wrap gap-5">
          <Text className={b ? "text-slate-500" : "text-teal-600"}>
            ● 入力 sin(ωt)
          </Text>
          <Text className={b ? "text-teal-600" : "text-orange-600"}>
            ● 出力の正弦波成分
          </Text>
          {b && <Text className="text-orange-600">┄ 基準の出力</Text>}
          <Text>1周期 {format((2 * Math.PI) / p.w)} 秒</Text>
        </View>
        <Text>
          過渡応答は含みません。不安定な系では実際の出力がこの波形に収束するとは限りません。
        </Text>
      </View>
    </Stack>
  );
}

function transferLabel(system: Settings) {
  const result = ltiSystemsExpression(system.expression, system.definitions);
  const [num, den] = result
    .split(";")
    .map((part) => polynomial(part.split("=")[1]));
  return "T(s) = (" + num + ") / (" + den + ")";
}

export default function FrequencyPage() {
  const [settings, setSettings] = useState<Settings>(initial);
  const [duration, setDuration] = useState("10");
  const [period, setPeriod] = useState("0.5");
  const [diagram, setDiagram] = useState(initialDiagram);
  const [revision, setRevision] = useState(0);
  const [diagramMode, setDiagramMode] = useState(false);
  const [transfer, setTransfer] = useState("");
  const [view, setView] = useState<
    "frequency" | "time" | "margins" | "discrete"
  >("frequency");
  const [applied, setApplied] = useState<Settings>();
  const [points, setPoints] = useState<ReturnType<typeof analyze>>();
  const [reference, setReference] = useState<{
    name: string;
    system: Settings;
    label: string;
  }>();
  const baseline = useMemo(() => {
    if (!reference || !applied || !points) return;
    try {
      return analyze({
        ...reference.system,
        low: applied.low,
        high: applied.high,
      });
    } catch (e) {
      return String(e);
    }
  }, [reference, applied, points]);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(true);
  useEffect(() => {
    let active = true;
    ensureClientSdkReady()
      .then(() => {
        if (active) {
          setTransfer(transferLabel(initial));
          setApplied(initial);
          setPoints(analyze(initial));
        }
      })
      .catch((e) => {
        if (active) setError(String(e));
      })
      .finally(() => {
        if (active) setBusy(false);
      });
    return () => {
      active = false;
    };
  }, []);
  function update(changes: Partial<Settings>) {
    setTransfer("");
    setApplied(undefined);
    setSettings({ ...settings, ...changes });
    setPoints(undefined);
    setError("");
  }
  function run(next: Settings, useDiagram = diagramMode, root = diagram.root) {
    setApplied(undefined);
    setPoints(undefined);
    setTransfer("");
    try {
      const system = useDiagram ? { ...next, ...compile(root) } : next;
      if (!useDiagram) setSettings(next);
      setTransfer(transferLabel(system));
      setApplied(system);
      setPoints(analyze(system));
      setError("");
    } catch (e) {
      setError(String(e));
    }
  }
  function switchMode(next: boolean) {
    setDiagramMode(next);
    run(settings, next);
  }
  return (
    <Page
      title="伝達関数とシステム応答"
      leading={<AppMenu />}
      actions={<ThemeSwitcher />}
    >
      <Stack gap="lg" className="max-w-6xl mx-auto">
        <Text>
          連続時間の伝達関数を入力して、周波数応答と時間応答を比較します。
        </Text>
        <View className="flex flex-wrap gap-2">
          <Button
            disabled={busy}
            aria-pressed={!diagramMode}
            variant={diagramMode ? "outline" : "solid"}
            onClick={() => switchMode(false)}
          >
            数式入力
          </Button>
          <Button
            disabled={busy}
            aria-pressed={diagramMode}
            variant={diagramMode ? "solid" : "outline"}
            onClick={() => switchMode(true)}
          >
            ブロック線図
          </Button>
        </View>
        {diagramMode ? (
          <DiagramEditor
            key={revision}
            diagram={diagram}
            change={(next) => {
              setDiagram(next);
              if (next.root !== diagram.root) update({});
            }}
          />
        ) : (
          <>
            <View className="flex flex-wrap gap-2">
              {presets.map((item) => (
                <Button
                  key={item.name}
                  disabled={busy}
                  variant={
                    settings.expression === item.expression &&
                    settings.definitions === item.definitions
                      ? "solid"
                      : "outline"
                  }
                  onClick={() => run({ ...initial, ...item })}
                >
                  {item.name}
                </Button>
              ))}
            </View>
            <View className="grid gap-5 md:grid-cols-2">
              <Stack gap="sm">
                <Text>伝達関数の定義</Text>
                <TextArea
                  aria-label="伝達関数の定義"
                  disabled={busy}
                  value={settings.definitions}
                  onChange={(e) => update({ definitions: e.target.value })}
                />
                <Text>
                  分子 | 分母 の順で、係数は定数項から並べます。G=1|1,1 は
                  1/(1+s) を表します。
                </Text>
              </Stack>
              <Stack gap="sm">
                <Text>合成式</Text>
                <Input
                  aria-label="合成式"
                  disabled={busy}
                  value={settings.expression}
                  onChange={(e) => update({ expression: e.target.value })}
                />
                <Text>直列 G*H、並列 G+H、負帰還 feedback(G,H)</Text>
              </Stack>
            </View>
          </>
        )}
        {!busy && (
          <DiagramLibrary
            compare={(root, name) => {
              const system = { ...settings, ...compile(root) };
              setReference({ name, system, label: transferLabel(system) });
            }}
            root={diagramMode ? diagram.root : undefined}
            load={(root) => {
              setRevision((r) => r + 1);
              setDiagram({ root, selection: "" });
              setDiagramMode(true);
              run(settings, true, root);
            }}
          />
        )}
        <View className="flex flex-wrap gap-4 items-end">
          <View className="grid grid-cols-2 gap-3">
            {(["low", "high"] as const).map((key) => {
              const name = key === "low" ? "下限" : "上限";
              return (
                <Stack key={key} gap="sm">
                  <Text>{name} [rad/s]</Text>
                  <Input
                    type="number"
                    step="any"
                    aria-label={name}
                    disabled={busy}
                    value={settings[key]}
                    onChange={(e) => update({ [key]: e.target.value })}
                  />
                </Stack>
              );
            })}
          </View>
          <Button disabled={busy} onClick={() => run(settings)}>
            応答を計算
          </Button>
          {diagramMode && applied && (
            <Button
              variant="outline"
              onClick={() => {
                setDiagramMode(false);
                run(applied, false);
              }}
            >
              合成式を数式入力に反映
            </Button>
          )}
        </View>
        {transfer && (
          <Text className="font-mono break-all rounded-lg bg-teal-500/10 p-3">
            {transfer}
          </Text>
        )}
        <View className="flex gap-3 flex-wrap items-center">
          <Button
            variant="outline"
            disabled={!applied}
            onClick={() => {
              if (applied)
                setReference({
                  system: applied,
                  name: applied.expression,
                  label: transfer,
                });
            }}
          >
            {reference ? "現在の応答で基準を更新" : "現在の応答を基準に固定"}
          </Button>
          {reference && (
            <Button variant="ghost" onClick={() => setReference(undefined)}>
              比較を解除
            </Button>
          )}
        </View>
        {reference && view !== "margins" && view !== "discrete" && (
          <Stack gap="sm" className="border-l-4 border-orange-400 pl-3">
            <Text className="break-all">
              比較基準「{reference.name}」 {reference.label}
            </Text>
            <Text>
              緑の実線が現在、橙の破線が基準です。差は現在値から基準値を引いた値です。
            </Text>
          </Stack>
        )}
        {busy && <Text>読み込み中…</Text>}
        <View className="flex flex-wrap gap-2">
          {(
            [
              ["frequency", "周波数応答"],
              ["time", "時間応答・極零点"],
              ["margins", "安定余裕"],
              ["discrete", "離散時間系"],
            ] as const
          ).map(([id, label]) => (
            <Button
              key={id}
              variant={view === id ? "solid" : "outline"}
              aria-pressed={view === id}
              onClick={() => setView(id)}
            >
              {label}
            </Button>
          ))}
        </View>
        {!busy && !applied && !error && (
          <Text>
            入力を変更しました。「応答を計算」でグラフを更新してください。
          </Text>
        )}
        {error && (view === "frequency" || !applied) && (
          <Text role="alert">計算できませんでした {error}</Text>
        )}
        {view === "frequency" && typeof baseline === "string" && (
          <Text role="alert">
            基準の周波数応答を計算できませんでした {baseline}
          </Text>
        )}
        {view === "frequency" && points && (
          <Results
            points={points}
            baseline={typeof baseline === "string" ? undefined : baseline}
          />
        )}
        {view === "discrete" && applied && (
          <Discrete system={applied} seconds={period} setSeconds={setPeriod} />
        )}
        {view === "margins" && applied && (
          <Margins system={applied} reference={reference?.system} />
        )}
        {view === "time" && applied && (
          <>
            <TimeDomain
              {...applied}
              reference={reference?.system}
              seconds={duration}
              setSeconds={setDuration}
            />
            <PoleZeroMap {...applied} />
          </>
        )}
        <LinkText href="/lti-systems/expression">
          伝達関数の数式入力を開く →
        </LinkText>
      </Stack>
    </Page>
  );
}
