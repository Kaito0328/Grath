import { useEffect, useRef, useState, type PointerEvent } from "react";
import { Button } from "../../design/baseComponents/Button";
import { Text } from "../../design/baseComponents/Text";
import { Stack } from "../../design/primitives/Stack";
import { predict, type Model } from "./model";

// Match MNIST's 20-pixel bounding box on a 28-pixel grid and center of mass.
function pixels(canvas: HTMLCanvasElement) {
  const alpha = canvas.getContext("2d")!.getImageData(0, 0, 280, 280).data;
  let left = 280,
    top = 280,
    right = 0,
    bottom = 0,
    mass = 0,
    mx = 0,
    my = 0;
  for (let i = 0; i < 280 * 280; i++) {
    const a = alpha[4 * i + 3];
    if (!a) continue;
    const x = i % 280,
      y = Math.floor(i / 280);
    left = Math.min(left, x);
    right = Math.max(right, x);
    top = Math.min(top, y);
    bottom = Math.max(bottom, y);
    mass += a;
    mx += a * x;
    my += a * y;
  }
  if (!mass) return null;
  const scale = 10 / Math.max(right - left + 1, bottom - top + 1);
  const grid = document.createElement("canvas");
  grid.width = grid.height = 14;
  const ctx = grid.getContext("2d")!;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(
    canvas,
    7 - (scale * mx) / mass,
    7 - (scale * my) / mass,
    280 * scale,
    280 * scale,
  );
  const data = ctx.getImageData(0, 0, 14, 14).data;
  return Float64Array.from({ length: 196 }, (_, i) => data[4 * i + 3] / 255);
}

export function DigitPad({ model }: { model: Model }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const [result, setResult] = useState("");
  useEffect(() => {
    if (!model.epoch) setResult("");
  }, [model.epoch]);
  function draw(e: PointerEvent<HTMLCanvasElement>) {
    const canvas = e.currentTarget;
    const ctx = canvas.getContext("2d")!;
    const rect = canvas.getBoundingClientRect();
    const x = ((e.clientX - rect.left) * 280) / rect.width,
      y = ((e.clientY - rect.top) * 280) / rect.height;
    if (e.type === "pointerdown") {
      canvas.setPointerCapture(e.pointerId);
      ctx.strokeStyle = "white";
      ctx.lineWidth = 24;
      ctx.lineCap = "round";
      ctx.beginPath();
      ctx.moveTo(x, y);
      setResult("");
    }
    if (canvas.hasPointerCapture(e.pointerId)) {
      ctx.lineTo(x, y);
      ctx.stroke();
    }
  }
  function classify() {
    const input = pixels(ref.current!);
    if (!input) return setResult("数字を描いてください");
    const scores = Array.from(predict(model, input), (p, i) => ({ p, i })).sort(
      (a, b) => b.p - a.p,
    );
    setResult(
      model.epoch +
        " 周目の予測　" +
        scores
          .slice(0, 3)
          .map(({ p, i }) => i + " (" + (p * 100).toFixed(1) + "%)")
          .join("　"),
    );
  }
  return (
    <Stack gap="md">
      <Text>
        数字を1文字描いてください。予測はボタンを押した時点のモデルを使います。
      </Text>
      <canvas
        width={280}
        height={280}
        className="touch-none bg-slate-950 max-w-full rounded-xl"
        aria-label="手書き数字"
        ref={ref}
        onPointerDown={draw}
        onPointerMove={draw}
      />
      <Stack direction="row">
        <Button onClick={classify} disabled={!model.epoch}>
          予測する
        </Button>
        <Button
          onClick={() => {
            ref.current?.getContext("2d")?.clearRect(0, 0, 280, 280);
            setResult("");
          }}
        >
          消去
        </Button>
      </Stack>
      <Text>{result}</Text>
    </Stack>
  );
}
