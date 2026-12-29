import { useState } from "react";
import { Stack } from "../../design/primitives/Stack";
import { View } from "../../design/primitives/View";
import { Text } from "../../design/baseComponents/Text";
import { Select } from "../../design/baseComponents/Select";
import { Button } from "../../design/baseComponents/Button";
import { Input } from "../../design/baseComponents/Input";
import { DiagramCanvas } from "./DiagramCanvas";
import {
  block,
  connections,
  expression,
  initialDiagram,
  nodes,
  replace,
  type Connection,
  type Diagram,
  type Node,
} from "./diagram";

type Props = {
  diagram: Diagram;
  change: (next: Diagram) => void;
};

export function DiagramEditor({ diagram, change }: Props) {
  const [history, setHistory] = useState<Diagram[]>([]);
  const { root, selection } = diagram;
  const items = nodes(root);
  const selected = items.find((item) => item.path === selection)!.node;
  const names = new Set(
    items.flatMap(({ node }) => (node.kind === "block" ? [node.name] : [])),
  );
  function select(path: string) {
    change({ root, selection: path });
  }
  function edit(next: Diagram) {
    setHistory((prev) => [...prev.slice(-49), diagram]);
    change(next);
  }
  function modify(next: Node) {
    edit({ root: replace(root, selection, next), selection });
  }
  function add(kind: Connection) {
    let id = 1;
    while (names.has("G" + id)) id++;
    const b = block("G" + id, kind === "feedback" ? "1" : "1,1");
    edit({
      root: replace(root, selection, { kind, a: selected, b }),
      selection: selection + "b",
    });
  }
  function remove() {
    const parentPath = selection.slice(0, -1);
    const parent = items.find((item) => item.path === parentPath)!.node;
    if (parent.kind === "block") return;
    edit({
      root: replace(
        root,
        parentPath,
        selection.endsWith("a") ? parent.b : parent.a,
      ),
      selection: parentPath,
    });
  }

  return (
    <Stack gap="md" className="min-w-0">
      <Text>
        図のブロックを選択して係数を編集します。接続を追加すると、選択中の部分と新しいブロックがつながります。
      </Text>
      <DiagramCanvas {...diagram} select={select} />
      <View className="flex flex-wrap gap-2 items-center">
        <Text>編集対象</Text>
        <Select
          className="max-w-[min(62vw,24rem)]"
          aria-label="編集対象"
          value={selection}
          onChange={(e) => select(e.target.value)}
          options={items.map(({ node, path }) => ({
            value: path,
            label:
              (path === "" ? "全体 · " : "") +
              (node.kind === "block"
                ? node.name
                : connections[node.kind] + " " + expression(node)),
          }))}
        />
        <Button size="sm" variant="outline" onClick={() => select("")}>
          全体を選択
        </Button>
        <Button
          size="sm"
          variant="ghost"
          disabled={!history.length}
          onClick={() => {
            change(history[history.length - 1]);
            setHistory(history.slice(0, -1));
          }}
        >
          元に戻す
        </Button>
        <Button size="sm" variant="ghost" onClick={() => edit(initialDiagram)}>
          初期化
        </Button>
      </View>
      {selected.kind === "block" ? (
        <Stack gap="sm">
          <View className="grid gap-3 sm:grid-cols-2">
            {(["numerator", "denominator"] as const).map((key) => {
              const title =
                selected.name + (key === "numerator" ? " の分子" : " の分母");
              return (
                <Stack key={key} gap="sm">
                  <Text>{title}</Text>
                  <Input
                    aria-label={title}
                    value={selected[key]}
                    onChange={(e) =>
                      modify({ ...selected, [key]: e.target.value })
                    }
                  />
                </Stack>
              );
            })}
          </View>
          <Text>
            定数項から順に係数を入力します。例えば 1,2,3 は 1 + 2s + 3s² です。
          </Text>
        </Stack>
      ) : (
        <View className="flex gap-3 items-center flex-wrap">
          <Text>接続方法</Text>
          <Select
            aria-label="接続方法"
            value={selected.kind}
            onChange={(e) =>
              modify({ ...selected, kind: e.target.value as Connection })
            }
            options={Object.entries(connections).map(([value, label]) => ({
              value,
              label,
            }))}
          />
          <Button
            variant="outline"
            onClick={() =>
              modify({ ...selected, a: selected.b, b: selected.a })
            }
          >
            経路を入れ替える
          </Button>
        </View>
      )}
      <View className="flex gap-2 flex-wrap">
        {(Object.keys(connections) as Connection[]).map((kind) => (
          <Button
            key={kind}
            variant="outline"
            disabled={names.size >= 12}
            onClick={() => add(kind)}
          >
            {connections[kind]}を追加
          </Button>
        ))}
        <Button
          color="danger"
          variant="ghost"
          disabled={!selection}
          onClick={remove}
        >
          選択部分を削除
        </Button>
      </View>
      {names.size >= 12 && <Text>ブロックは最大12個です。</Text>}
      <Text className="font-mono break-all">合成式 {expression(root)}</Text>
    </Stack>
  );
}
