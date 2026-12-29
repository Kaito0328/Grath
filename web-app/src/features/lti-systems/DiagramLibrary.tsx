import { useState } from "react";
import { Button } from "../../design/baseComponents/Button";
import { Input } from "../../design/baseComponents/Input";
import { Select } from "../../design/baseComponents/Select";
import { Text } from "../../design/baseComponents/Text";
import { Stack } from "../../design/primitives/Stack";
import { View } from "../../design/primitives/View";
import { useVariableManagerStore } from "../../stores/variableManager/store";
import { decodeDiagram, diagramKind, encodeDiagram } from "./savedDiagram";
import { type Node } from "./diagram";

type Props = {
  root?: Node;
  load: (root: Node) => void;
  compare: (root: Node, name: string) => void;
};

export function DiagramLibrary({ root, load, compare }: Props) {
  const entries = useVariableManagerStore((s) => s.entries).filter(
    (e) => e.kind === diagramKind,
  );
  const save = useVariableManagerStore((s) => s.save);
  const touch = useVariableManagerStore((s) => s.touch);
  const [name, setName] = useState("");
  const [id, setId] = useState("");
  const [status, setStatus] = useState("");
  const selected = entries.find((e) => e.id === id);
  const existing = entries.some((e) => e.name === name.trim());

  function store() {
    if (!root || !name.trim()) return;
    try {
      const value = encodeDiagram(root);
      save({ kind: diagramKind, name: name.trim(), value });
      const saved = useVariableManagerStore
        .getState()
        .listByKind(diagramKind)
        .find((e) => e.name === name.trim());
      setId(saved?.id ?? "");
      setStatus("「" + name.trim() + "」をこのブラウザに保存しました。");
      setName("");
    } catch (e) {
      setStatus(String(e));
    }
  }

  function restore(asReference: boolean) {
    if (!selected) return;
    try {
      const saved = decodeDiagram(selected.value);
      if (asReference) compare(saved, selected.name);
      else load(saved);
      touch(selected.id);
      if (!asReference) setName("");
      setStatus(
        asReference ? "" : "「" + selected.name + "」を読み込みました。",
      );
    } catch (e) {
      setStatus(String(e));
    }
  }

  if (!root && !entries.length) return null;
  return (
    <Stack gap="sm" className="rounded-xl border border-slate-400/30 p-4">
      <Text className="font-semibold">変数管理 · ブロック線図</Text>
      {root && (
        <View className="flex flex-wrap gap-2">
          <Input
            aria-label="線図名"
            placeholder="線図名"
            className="max-w-xs"
            value={name}
            onChange={(e) => {
              setName(e.target.value);
              setStatus("");
            }}
          />
          <Button disabled={!name.trim()} onClick={store}>
            {existing ? "同名の線図を上書き保存" : "線図を保存"}
          </Button>
        </View>
      )}
      {entries.length > 0 && (
        <View className="flex flex-wrap gap-2">
          <Select
            aria-label="保存した線図"
            className="max-w-[min(68vw,20rem)]"
            options={[
              { value: "", label: "保存した線図を選択" },
              ...entries.map((e) => ({ value: e.id, label: e.name })),
            ]}
            value={selected?.id ?? ""}
            onChange={(e) => {
              setId(e.target.value);
              setStatus("");
            }}
          />
          <Button
            variant="outline"
            disabled={!selected}
            onClick={() => restore(false)}
          >
            線図を読み込む
          </Button>
          <Button
            variant="outline"
            disabled={!selected}
            onClick={() => restore(true)}
          >
            保存した線図と比較
          </Button>
        </View>
      )}
      {status && <Text role="status">{status}</Text>}
    </Stack>
  );
}
