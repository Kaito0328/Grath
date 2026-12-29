export const connections = {
  series: "直列",
  parallel: "並列",
  feedback: "負帰還",
};
export type Connection = keyof typeof connections;
export type Block = {
  kind: "block";
  name: string;
  numerator: string;
  denominator: string;
};
export type Node = Block | { kind: Connection; a: Node; b: Node };
export type Diagram = { root: Node; selection: string };

export function block(name: string, denominator = "1"): Block {
  return { kind: "block", name, numerator: "1", denominator };
}
export const initialDiagram: Diagram = {
  root: block("G1", "1,1"),
  selection: "",
};

export function nodes(node: Node, path = ""): { node: Node; path: string }[] {
  return [
    { node, path },
    ...(node.kind === "block"
      ? []
      : [...nodes(node.a, path + "a"), ...nodes(node.b, path + "b")]),
  ];
}

export function replace(root: Node, path: string, next: Node): Node {
  if (!path) return next;
  if (root.kind === "block") throw Error("選択した接続が見つかりません");
  const side = path[0] === "a" ? "a" : "b";
  return { ...root, [side]: replace(root[side], path.slice(1), next) };
}

export function expression(node: Node): string {
  if (node.kind === "block") return node.name;
  const a = expression(node.a),
    b = expression(node.b);
  return node.kind === "feedback"
    ? "feedback(" + a + "," + b + ")"
    : "(" + a + (node.kind === "parallel" ? "+" : "*") + b + ")";
}

export function compile(root: Node) {
  const definitions: string[] = [];
  for (const { node } of nodes(root)) {
    if (node.kind !== "block") continue;
    for (const field of [node.numerator, node.denominator]) {
      if (
        !field
          .split(",")
          .every(
            (value) =>
              /^[+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?$/i.test(value.trim()) &&
              Number.isFinite(Number(value)),
          )
      ) {
        throw Error(
          node.name + " の係数をカンマ区切りの数値で入力してください。",
        );
      }
    }
    if (node.denominator.split(",").every((x) => Number(x) === 0))
      throw Error(node.name + " の分母がゼロです。");
    definitions.push(node.name + "=" + node.numerator + "|" + node.denominator);
  }
  return { expression: expression(root), definitions: definitions.join("\n") };
}

export function polynomial(csv: string) {
  const terms = csv
    .split(",")
    .map((value, i) => {
      const n = Number(value);
      if (!n) return "";
      const factor = i && Math.abs(n) === 1 ? "" : String(Math.abs(n));
      return (
        (n < 0 ? "−" : "+") + factor + (i === 0 ? "" : i === 1 ? "s" : "s^" + i)
      );
    })
    .reverse()
    .join("");
  return terms.replace(/^\+/, "") || "0";
}
