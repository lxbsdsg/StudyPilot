import { FileSearch } from "lucide-react";
import { useState } from "react";
import type { WorkspaceData } from "../types";
import { accountName } from "../lib/format";
import { Button, Field } from "./Primitives";

export function PigaiLookup({
  accounts,
  onLookup,
}: {
  accounts: WorkspaceData["accounts"];
  onLookup: (accountId: string, essayId: string) => Promise<void>;
}) {
  const [accountId, setAccountId] = useState(accounts[0]?.id || "");
  const [essayId, setEssayId] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const submit = async () => {
    if (busy) return;
    setError("");
    if (!/^\d+$/.test(essayId.trim())) {
      setError("请输入数字作文号");
      return;
    }
    setBusy(true);
    try {
      await onLookup(accountId, essayId.trim());
      setEssayId("");
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : "查询失败");
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="surface lookup-panel">
      <span className="lookup-icon"><FileSearch size={20} /></span>
      <div className="lookup-copy">
        <strong>批改网作文号</strong>
        <small>直接定位指定作文并添加到本地任务</small>
      </div>
      <Field label="账号">
        <select value={accountId} onChange={(event) => setAccountId(event.target.value)}>
          {accounts.map((account) => (
            <option key={account.id} value={account.id}>{accountName(account)}</option>
          ))}
        </select>
      </Field>
      <Field label="作文号">
        <input
          inputMode="numeric"
          value={essayId}
          onChange={(event) => setEssayId(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") void submit();
          }}
          placeholder="例如 3457245"
        />
      </Field>
      <Button variant="primary" onClick={submit} disabled={busy}>
        {busy ? "查询中…" : "查询作文"}
      </Button>
      {error && <span className="form-error lookup-error" role="alert">{error}</span>}
    </section>
  );
}
