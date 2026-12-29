import { Text } from "../../design/baseComponents/Text";
import { View } from "../../design/primitives/View";
import { format } from "./ResponsePlot";

export function Comparison({
  rows,
}: {
  rows: [string, number, number, string][];
}) {
  return (
    <View className="overflow-x-auto">
      <table
        aria-label="応答の比較"
        className="w-full text-sm whitespace-nowrap text-right tabular-nums"
      >
        <thead>
          <tr>
            <th className="text-left">測定値</th>
            <th className="px-2 text-teal-600">現在</th>
            <th className="px-2 text-orange-600">基準</th>
            <th className="px-2">差（現在 − 基準）</th>
          </tr>
        </thead>
        <tbody>
          {rows.map(([name, current, base, unit]) => (
            <tr className="border-t border-slate-400/30" key={name}>
              <td className="py-2 text-left">
                <Text>
                  {name} {unit}
                </Text>
              </td>
              {[current, base, current - base].map((v, i) => (
                <td key={i} className="px-2">
                  {v === -Infinity ? "−∞" : format(v)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </View>
  );
}
