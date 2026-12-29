import { Stack } from "../../design/primitives/Stack";
import { Text } from "../../design/baseComponents/Text";

export function format(v: number) {
  return Number.isFinite(v) ? String(Number(v.toPrecision(4))) : "—";
}

type Props = {
  title: string;
  series: number[][];
  ticks: string[];
  cursor?: number;
  comparison?: boolean;
  select?: (index: number) => void;
};

export function ResponsePlot({
  title,
  series,
  ticks,
  cursor,
  select,
  comparison,
}: Props) {
  const valid = series.flat().filter(Number.isFinite);
  const lower = Math.min(...valid, 0),
    upper = Math.max(...valid, 0);
  const padding = Math.max((upper - lower) * 0.07, 0.1);
  const min = lower - padding,
    max = upper + padding;
  const last = series[0].length - 1;
  const x = (i: number) => 76 + (584 * i) / last;
  const y = (v: number) => 14 + 144 * (1 - (v - min) / (max - min));
  const colors =
    series.length === 3
      ? ["#94a3b8", "#0d9488", "#f97316"]
      : ["#0d9488", "#f97316"];
  return (
    <Stack gap="sm">
      <Text className="font-semibold">{title}</Text>
      <svg
        viewBox="0 0 694 194"
        role="img"
        aria-label={title}
        className={select ? "cursor-crosshair w-full" : "w-full"}
        onPointerDown={(e) => {
          if (!select) return;
          const box = e.currentTarget.getBoundingClientRect();
          const fraction =
            (((e.clientX - box.left) * 694) / box.width - 76) / 584;
          select(Math.round(Math.max(0, Math.min(1, fraction)) * last));
        }}
      >
        {[0, 1, 2, 3, 4].map((i) => {
          const v = min + ((max - min) * i) / 4;
          return (
            <g key={i}>
              <path
                d={"M76 " + y(v) + "h584"}
                stroke="currentColor"
                opacity=".14"
              />
              <text
                x="68"
                y={y(v) + 5}
                fill="currentColor"
                fontSize="14"
                textAnchor="end"
              >
                {format(v)}
              </text>
            </g>
          );
        })}
        {ticks.map((label, i) => {
          const position = x((i * last) / (ticks.length - 1));
          return (
            <g key={i}>
              <path
                d={"M" + position + " 14v144"}
                stroke="currentColor"
                opacity=".14"
              />
              <text
                x={position}
                y="181"
                fill="currentColor"
                fontSize="14"
                textAnchor="middle"
              >
                {label}
              </text>
            </g>
          );
        })}
        <path d={"M76 " + y(0) + "h584"} stroke="currentColor" opacity=".36" />
        {series.map((values, k) => (
          <path
            key={k}
            fill="none"
            stroke={colors[k]}
            strokeDasharray={
              comparison && k === series.length - 1 ? "7 5" : undefined
            }
            strokeWidth="2.8"
            d={values
              .map((v, i) =>
                Number.isFinite(v)
                  ? (i && Number.isFinite(values[i - 1]) ? "L" : "M") +
                    x(i) +
                    " " +
                    y(v)
                  : "",
              )
              .join(" ")}
          />
        ))}
        {cursor !== undefined && (
          <g>
            <path
              d={"M" + x(cursor) + " 14v144"}
              stroke="currentColor"
              strokeDasharray="5 4"
            />
            {series.map(
              (values, k) =>
                Number.isFinite(values[cursor]) && (
                  <circle
                    key={k}
                    cx={x(cursor)}
                    cy={y(values[cursor])}
                    r={k === 0 ? 6 : 4}
                    fill={colors[k]}
                    stroke="white"
                  />
                ),
            )}
          </g>
        )}
      </svg>
    </Stack>
  );
}
