import { type ReactNode, useId } from "react";
import { View } from "../../design/primitives/View";
import { type Node, type Diagram, polynomial } from "./diagram";

type Drawing = { width: number; height: number; port: number; body: ReactNode };

export function DiagramCanvas({
  root,
  selection,
  select,
}: Diagram & { select: (path: string) => void }) {
  const id = useId().replaceAll(":", "");
  const arrow = "url(#" + id + ")";
  function wire(d: string, end = true) {
    return (
      <path
        d={d}
        stroke="currentColor"
        strokeWidth="1.6"
        fill="none"
        markerEnd={end ? arrow : undefined}
      />
    );
  }
  function junction(x: number, y: number, feedback: boolean) {
    return (
      <g transform={"translate(" + x + " " + y + ")"}>
        <circle r={14} fill="none" stroke="currentColor" strokeWidth="1.5" />
        <text textAnchor="middle" y="5" fontSize="16" fill="currentColor">
          +
        </text>
        {feedback && (
          <text x="-20" y="25" fill="currentColor" fontSize="18">
            −
          </text>
        )}
      </g>
    );
  }
  function draw(node: Node, path: string, reverse = false): Drawing {
    const active = selection === path;
    if (node.kind === "block") {
      const clip = (v: string) => (v.length > 16 ? v.slice(0, 14) + "…" : v);
      return {
        width: 160,
        height: 100,
        port: 50,
        body: (
          <g
            role="button"
            aria-label={"ブロック " + node.name}
            aria-pressed={active}
            tabIndex={0}
            className="cursor-pointer"
            onClick={() => select(path)}
            onKeyDown={(e) => {
              if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                select(path);
              }
            }}
          >
            <rect
              y="6"
              width="160"
              height="88"
              rx="10"
              fill="#0d9488"
              fillOpacity={active ? 0.18 : 0.05}
              stroke={active ? "#0d9488" : "currentColor"}
              strokeWidth={active ? 3 : 1.4}
            />
            <g
              transform={reverse ? "translate(160 0) scale(-1 1)" : undefined}
              fill="currentColor"
              textAnchor="middle"
              fontSize="13"
            >
              <text x="80" y="27" fontWeight="bold">
                {node.name}
              </text>
              <text x="80" y="49">
                {clip(polynomial(node.numerator))}
              </text>
              <path d="M16 57H144" stroke="currentColor" />
              <text x="80" y="77">
                {clip(polynomial(node.denominator))}
              </text>
            </g>
          </g>
        ),
      };
    }
    const feedback = node.kind === "feedback";
    const a = draw(node.a, path + "a", reverse);
    const b = draw(node.b, path + "b", feedback ? !reverse : reverse);
    const series = node.kind === "series";
    const width = series
      ? a.width + 56 + b.width
      : Math.max(a.width, b.width) + 144;
    const height = series
      ? Math.max(a.port, b.port) +
        Math.max(a.height - a.port, b.height - b.port)
      : a.height + 36 + b.height;
    const port = series
      ? Math.max(a.port, b.port)
      : feedback
        ? a.port
        : a.height + 18;
    const top = series ? port - a.port : 0,
      bottom = series ? port - b.port : a.height + 36;
    const x1 = series ? 0 : (width - a.width) / 2,
      x2 = series ? a.width + 56 : (width - b.width) / 2;
    const y1 = top + a.port,
      y2 = bottom + b.port;
    const left = 28,
      right = width - 28;
    const fork = feedback ? right : left;
    return {
      width,
      height,
      port,
      body: (
        <g>
          {active && (
            <rect
              x="-7"
              y="-3"
              width={width + 14}
              height={height + 6}
              rx="12"
              fill="none"
              stroke="#0d9488"
              strokeDasharray="6 4"
            />
          )}
          <g transform={"translate(" + x1 + " " + top + ")"}>{a.body}</g>
          <g
            transform={
              "translate(" +
              (feedback ? x2 + b.width : x2) +
              " " +
              bottom +
              ")" +
              (feedback ? " scale(-1 1)" : "")
            }
          >
            {b.body}
          </g>
          {series ? (
            wire("M" + a.width + " " + port + "H" + x2)
          ) : (
            <>
              <circle cx={fork} cy={port} r="3.5" fill="currentColor" />
              {junction(feedback ? left : right, port, feedback)}
              {feedback ? (
                <>
                  {wire("M0 " + port + "H" + (left - 14))}
                  {wire("M" + (left + 14) + " " + port + "H" + x1)}
                  {wire("M" + (x1 + a.width) + " " + port + "H" + width, false)}
                  {wire(
                    "M" + right + " " + port + "V" + y2 + "H" + (x2 + b.width),
                  )}
                  {wire("M" + x2 + " " + y2 + "H" + left + "V" + (port + 14))}
                </>
              ) : (
                <>
                  {wire("M0 " + port + "H" + left, false)}
                  {wire("M" + left + " " + port + "V" + y1 + "H" + x1)}
                  {wire("M" + left + " " + port + "V" + y2 + "H" + x2)}
                  {wire(
                    "M" +
                      (x1 + a.width) +
                      " " +
                      y1 +
                      "H" +
                      right +
                      "V" +
                      (port - 14),
                  )}
                  {wire(
                    "M" +
                      (x2 + b.width) +
                      " " +
                      y2 +
                      "H" +
                      right +
                      "V" +
                      (port + 14),
                  )}
                  {wire("M" + (right + 14) + " " + port + "H" + width, false)}
                </>
              )}
            </>
          )}
        </g>
      ),
    };
  }
  const { width, height, port, body } = draw(root, "");
  return (
    <View className="overflow-auto max-h-[60vh] rounded-xl border border-slate-400/30">
      <svg
        className="mx-auto max-w-none"
        width={width + 176}
        height={height + 40}
        aria-label="ブロック線図"
      >
        <defs>
          <marker
            id={id}
            viewBox="0 0 10 10"
            refX="10"
            refY="5"
            markerWidth="6"
            markerHeight="6"
            orient="auto"
          >
            <path d="M0 0L10 5L0 10Z" fill="currentColor" />
          </marker>
        </defs>
        <g transform="translate(88 20)">
          <text x="-76" y={port + 5} fontSize="14" fill="currentColor">
            入力
          </text>
          {wire("M-42 " + port + "H0")}
          {body}
          {wire("M" + width + " " + port + "h42")}
          <text x={width + 48} y={port + 5} fontSize="14" fill="currentColor">
            出力
          </text>
        </g>
      </svg>
    </View>
  );
}
