"use client";

import { useEffect, useRef, useState } from "react";
import { pitchHz } from "@my-project/client-sdk";
import { ensureClientSdkReady } from "../../../shared/wasm/ensureClientSdkReady";
import { Page } from "../../../design/layouts/Page";
import { AppMenu } from "../../../shared/nav/AppMenu";
import { ThemeSwitcher } from "../../../design/features/ThemeSwitcher";
import { Stack } from "../../../design/primitives/Stack";
import { View } from "../../../design/primitives/View";
import { Text } from "../../../design/baseComponents/Text";
import { Button } from "../../../design/baseComponents/Button";
import { Input } from "../../../design/baseComponents/Input";

function tune(hz: number) {
  if (!hz) return "音程を検出できません";
  const pitch = 69 + 12 * Math.log2(hz / 440);
  const note = Math.round(pitch);
  const cents = Math.round(100 * (pitch - note));
  const name = [
    "C",
    "C♯",
    "D",
    "D♯",
    "E",
    "F",
    "F♯",
    "G",
    "G♯",
    "A",
    "A♯",
    "B",
  ][note % 12];
  return (
    name +
    (Math.floor(note / 12) - 1) +
    "　" +
    hz.toFixed(1) +
    " Hz　" +
    (cents > 0 ? "+" : "") +
    cents +
    " cent"
  );
}

function Plot({ values, title }: { values: number[]; title: string }) {
  return (
    <Stack gap="sm">
      <Text>{title}</Text>
      <svg
        viewBox="0 0 800 150"
        role="img"
        aria-label={title}
        className="bg-slate-950 rounded-xl"
      >
        {[25, 75, 125].map((y) => (
          <path key={y} d={"M0 " + y + "h800"} stroke="#334155" />
        ))}
        <polyline
          points={values
            .map(
              (v, i) => (800 * i) / (values.length - 1) + "," + (150 - 150 * v),
            )
            .join(" ")}
          fill="none"
          stroke="#5eead4"
          strokeWidth="2"
        />
      </svg>
    </Stack>
  );
}

export default function AudioPage() {
  const close = useRef<(() => void) | null>(null);
  const [mode, setMode] = useState("");
  const [frequency, setFrequency] = useState("440");
  const [status, setStatus] = useState("入力を選択してください");
  const [wave, setWave] = useState<number[]>([]);
  const [spectrum, setSpectrum] = useState<number[]>([]);
  useEffect(() => () => close.current?.(), []);

  function stop() {
    close.current?.();
    close.current = null;
    setMode("");
    setStatus("停止中");
    setWave([]);
    setSpectrum([]);
  }

  async function start(mic: boolean) {
    stop();
    const hz = Number(frequency);
    if (!mic && !(hz >= 60 && hz <= 1400)) {
      setStatus("60〜1400 Hz の範囲で指定してください");
      return;
    }
    let ctx: AudioContext | undefined;
    let stream: MediaStream | undefined;
    let timer: number | undefined;
    let cancelled = false;
    close.current = () => {
      cancelled = true;
      window.clearInterval(timer);
      stream?.getTracks().forEach((track) => track.stop());
      void ctx?.close();
    };
    setMode(mic ? "マイク" : "基準音");
    setStatus("準備中");
    try {
      const audio = new AudioContext();
      ctx = audio;
      await Promise.all([audio.resume(), ensureClientSdkReady()]);
      if (cancelled) return;
      const analyser = audio.createAnalyser();
      analyser.fftSize = audio.sampleRate > 96000 ? 8192 : 4096;
      analyser.smoothingTimeConstant = 0.45;
      if (mic) {
        stream = await navigator.mediaDevices.getUserMedia({
          audio: {
            echoCancellation: false,
            autoGainControl: false,
            noiseSuppression: false,
          },
        });
        if (cancelled) {
          stream.getTracks().forEach((track) => track.stop());
          return;
        }
        audio.createMediaStreamSource(stream).connect(analyser);
      } else {
        const source = audio.createOscillator();
        source.frequency.value = hz;
        source.connect(analyser);
        source.start();
      }
      const samples = new Float32Array(analyser.fftSize);
      const bins = new Uint8Array(analyser.frequencyBinCount);
      timer = window.setInterval(() => {
        analyser.getFloatTimeDomainData(samples);
        analyser.getByteFrequencyData(bins);
        setStatus(tune(pitchHz(Float64Array.from(samples), audio.sampleRate)));
        setWave(
          Array.from(
            { length: 800 },
            (_, i) =>
              0.5 +
              0.48 * samples[Math.floor((i * audio.sampleRate * 0.02) / 800)],
          ),
        );
        setSpectrum(
          Array.from(
            bins.slice(
              0,
              1 + Math.floor((4000 * samples.length) / audio.sampleRate),
            ),
            (v) => v / 255,
          ),
        );
      }, 80);
    } catch (e) {
      if (!cancelled) {
        stop();
        setStatus("入力を開始できませんでした　" + String(e));
      }
    }
  }

  return (
    <Page
      title="音声解析・チューナー"
      leading={<AppMenu />}
      actions={<ThemeSwitcher />}
    >
      <Stack gap="lg" className="max-w-4xl mx-auto">
        <Text>
          単音の高さを A4 = 440 Hz
          に対する音名とずれで表示します。マイク音声はブラウザ内で処理します。
        </Text>
        <View className="flex flex-wrap items-center gap-3">
          <Button onClick={() => start(true)}>マイクを使う</Button>
          <Input
            aria-label="基準音 Hz"
            className="max-w-28"
            type="number"
            min={60}
            max={1400}
            value={frequency}
            onChange={(e) => setFrequency(e.target.value)}
          />
          <Button onClick={() => start(false)}>基準音を解析</Button>
          <Button disabled={!mode} onClick={stop}>
            停止
          </Button>
        </View>
        <Text>
          基準音はスピーカーに出力されません。周波数を変更したらもう一度解析してください。
        </Text>
        <Text>{mode}</Text>
        <Text className="text-2xl font-mono">{status}</Text>
        <Plot values={wave} title="波形　0 〜 20 ms" />
        <Plot
          values={spectrum}
          title="振幅スペクトル　0 〜 4 kHz（−100 〜 −30 dB）"
        />
      </Stack>
    </Page>
  );
}
