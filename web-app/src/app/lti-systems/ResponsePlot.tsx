import { Stack } from "../../design/primitives/Stack";
import { Text } from "../../design/baseComponents/Text";

export function format(v: number) {
  return Number.isFinite(v) ? String(Number(v.toPrecision(4))) : "—";
}

export type Marker = {
  index: number;
  value: number;
  target?: number;
  label: string;
  color: string;
};
type Props = {
  sampleStride?: number;
  markers?: Marker[];
  guides?: number[];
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
  sampleStride,
  markers = [],
  guides = [],
}: Props) {
  const valid = [
    ...series.flat(),
    ...guides,
    ...markers.flatMap((m) => [m.value, m.target ?? m.value]),
  ].filter(Number.isFinite);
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
        {guides.map((v) => (
          <g key={v}>
            <path
              d={"M76 " + y(v) + "h584"}
              stroke="currentColor"
              strokeDasharray="4 4"
              opacity=".6"
            />
            <text
              x={655}
              y={y(v) - 4}
              textAnchor="end"
              fontSize="13"
              fill="currentColor"
            >
              {format(v)}
            </text>
          </g>
        ))}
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
              .map((v, i) => {
                if (!Number.isFinite(v)) return "";
                const connected = i > 0 && Number.isFinite(values[i - 1]);
                if (connected && sampleStride && k > 0)
                  return "H" + x(i) + "V" + y(v);
                return (connected ? "L" : "M") + x(i) + " " + y(v);
              })
              .join(" ")}
          />
        ))}
        {sampleStride &&
          series.slice(1).map((values, k) => (
            <g key={k} fill={colors[k + 1]}>
              {values.map((v, i) =>
                i % sampleStride === 0 && Number.isFinite(v) ? (
                  <circle key={i} cx={x(i)} cy={y(v)} r={k === 0 ? 3.5 : 2} />
                ) : null,
              )}
            </g>
          ))}
        {markers.map(({ index, value, target, color, label }, i) => (
          <g key={i} stroke={color}>
            <title>{label}</title>
            <path
              d={"M" + x(index) + " 14V158"}
              strokeDasharray="3 4"
              opacity=".65"
            />
            {target !== undefined && (
              <path
                d={"M" + x(index) + " " + y(value) + "V" + y(target)}
                strokeWidth="3"
              />
            )}
            <circle
              cx={x(index)}
              cy={y(value)}
              r={target === undefined ? 6 : 4}
              fill={target === undefined ? "white" : color}
              strokeWidth="2"
            />
          </g>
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
