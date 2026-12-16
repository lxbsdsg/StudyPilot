import { useCallback } from "react";
import { lookupPigaiEssay, openTask, restoreTask, updateTaskStatus } from "../api";
import type { CompletedTask, Task, TaskStatus } from "../types";
import { readError, type ActionContext } from "./actions";

export function useTaskActions({ notify, refreshWorkspace }: ActionContext) {
  const changeTaskStatus = useCallback(
    async (task: Task, status: TaskStatus) => {
      try {
        await updateTaskStatus(task.id, status);
        await refreshWorkspace();
        notify(
          status === "completed"
            ? "任务已完成"
            : status === "ignored"
              ? "任务已忽略"
              : "任务已恢复为待完成",
        );
      } catch (cause) {
        notify(readError(cause, "任务状态更新失败"), "error");
      }
    },
    [notify, refreshWorkspace],
  );

  const restoreCompleted = useCallback(
    async (task: CompletedTask) => {
      try {
        await restoreTask(task.id);
        await refreshWorkspace();
        notify("任务已恢复为待完成");
      } catch (cause) {
        notify(readError(cause, "恢复任务失败"), "error");
      }
    },
    [notify, refreshWorkspace],
  );

  const open = useCallback(
    async (task: Task) => {
      try {
        await openTask(task);
      } catch (cause) {
        notify(readError(cause, "无法打开学习平台"), "error");
      }
    },
    [notify],
  );

  const lookupEssay = useCallback(
    async (accountId: string, essayId: string) => {
      await lookupPigaiEssay(accountId, essayId);
      await refreshWorkspace();
      notify("作文已添加到学习任务");
    },
    [notify, refreshWorkspace],
  );

  return { changeTaskStatus, restoreCompleted, open, lookupEssay };
}
