import { compile, type Node } from "./diagram";

export const diagramKind = "lti-systems.diagram";

export function encodeDiagram(root: Node) {
  compile(root);
  return JSON.stringify({ version: 1, root });
}

export function decodeDiagram(value: string): Node {
  const invalid = () => new Error("線図の保存形式が正しくありません。");
  let parsed;
  try {
    parsed = JSON.parse(value);
  } catch {
    throw invalid();
  }
  if (parsed?.version !== 1) throw invalid();
  // 12 ブロックの二分木は接続を含めて最大 23 ノード。
  let remaining = 23;
  const names = new Set<string>();
  function read(raw: unknown): Node {
    if (--remaining < 0 || !raw || typeof raw !== "object") throw invalid();
    const obj = raw as Record<string, unknown>;
    const { kind, name, numerator, denominator } = obj;
    if (kind === "block") {
      if (
        typeof name !== "string" ||
        !/^G([1-9]|1[0-2])$/.test(name) ||
        names.has(name) ||
        typeof numerator !== "string" ||
        typeof denominator !== "string"
      )
        throw invalid();
      names.add(name);
      return { kind, name, numerator, denominator };
    }
    if (kind !== "feedback" && kind !== "series" && kind !== "parallel")
      throw invalid();
    return { kind, a: read(obj.a), b: read(obj.b) };
  }
  const root = read(parsed.root);
  compile(root);
  return root;
}
