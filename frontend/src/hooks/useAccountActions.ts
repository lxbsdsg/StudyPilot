import { useCallback, useState } from "react";
import { addAccount, deleteAccount, refreshAccount, refreshAll } from "../api";
import { accountName } from "../lib/format";
import type { Account, AccountInput } from "../types";
import { readError, type ActionContext } from "./actions";

export function useAccountActions({ notify, refreshWorkspace }: ActionContext) {
  const [syncing, setSyncing] = useState(false);
  const [refreshingAccountId, setRefreshingAccountId] = useState<string | null>(null);

  const syncAll = useCallback(async () => {
    if (syncing || refreshingAccountId) return;
    setSyncing(true);
    notify("正在同步全部学习账号", "info");
    try {
      const results = await refreshAll();
      await refreshWorkspace();
      const succeeded = results.filter((result) => result.ok).length;
      const failed = results.length - succeeded;
      notify(
        failed
          ? `同步完成：${succeeded} 个成功，${failed} 个需要处理`
          : `已同步 ${succeeded} 个账号`,
        failed ? "error" : "success",
      );
    } catch (cause) {
      notify(readError(cause, "全部账号同步失败"), "error");
    } finally {
      setSyncing(false);
    }
  }, [notify, refreshWorkspace, refreshingAccountId, syncing]);

  const syncAccount = useCallback(
    async (account: Account) => {
      if (refreshingAccountId || syncing) return;
      setRefreshingAccountId(account.id);
      notify(`正在同步 ${accountName(account)}`, "info");
      try {
        const result = await refreshAccount(account.id);
        if (!result.ok) throw new Error(result.error || "账号同步失败");
        await refreshWorkspace();
        notify(`${accountName(account)} 已同步`);
      } catch (cause) {
        await refreshWorkspace();
        notify(readError(cause, "账号同步失败"), "error");
      } finally {
        setRefreshingAccountId(null);
      }
    },
    [notify, refreshWorkspace, refreshingAccountId, syncing],
  );

  const createAccountAndSync = useCallback(
    async (input: AccountInput) => {
      const account = await addAccount(input);
      try {
        const result = await refreshAccount(account.id);
        if (!result.ok) throw new Error(result.error || "账号同步失败");
        notify("账号已添加并完成同步");
      } catch (cause) {
        notify(`账号已添加，但同步失败：${readError(cause, "请稍后重试")}`, "error");
      }
      await refreshWorkspace();
    },
    [notify, refreshWorkspace],
  );

  const removeAccount = useCallback(
    async (account: Account) => {
      const confirmed = window.confirm(
        `确定删除账号“${accountName(account)}”吗？该账号的本地课程、任务和提醒也会一并移除。`,
      );
      if (!confirmed) return;
      try {
        await deleteAccount(account.id);
        await refreshWorkspace();
        notify("账号及其本地数据已移除");
      } catch (cause) {
        notify(readError(cause, "删除账号失败"), "error");
      }
    },
    [notify, refreshWorkspace],
  );

  return { syncing, refreshingAccountId, syncAll, syncAccount, createAccountAndSync, removeAccount };
}
