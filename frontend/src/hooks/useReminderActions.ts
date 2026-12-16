import { useCallback } from "react";
import { createReminder, createTaskReminder, deleteReminder, updateReminder } from "../api";
import type { Reminder, RepeatRule, Task } from "../types";
import { readError, type ActionContext } from "./actions";

export function useReminderActions({ notify, refreshWorkspace }: ActionContext) {
  const addTaskReminder = useCallback(
    async (
      task: Task,
      input: {
        mode: "countdown" | "absolute";
        offset_minutes?: number;
        remind_at?: string;
      },
    ) => {
      await createTaskReminder(task.id, input);
      await refreshWorkspace();
      notify("任务提醒已创建");
    },
    [notify, refreshWorkspace],
  );

  const addStandaloneReminder = useCallback(
    async (input: { title: string; remind_at: string; repeat_rule: RepeatRule }) => {
      await createReminder(input);
      await refreshWorkspace();
      notify("提醒已添加到计划");
    },
    [notify, refreshWorkspace],
  );

  const toggleReminder = useCallback(
    async (reminder: Reminder) => {
      try {
        await updateReminder(reminder.id, !reminder.enabled);
        await refreshWorkspace();
        notify(reminder.enabled ? "提醒已停用" : "提醒已重新启用");
      } catch (cause) {
        notify(readError(cause, "提醒状态更新失败"), "error");
      }
    },
    [notify, refreshWorkspace],
  );

  const removeReminder = useCallback(
    async (reminder: Reminder) => {
      if (!window.confirm("确定删除这条提醒吗？")) return;
      try {
        await deleteReminder(reminder.id);
        await refreshWorkspace();
        notify("提醒已删除");
      } catch (cause) {
        notify(readError(cause, "删除提醒失败"), "error");
      }
    },
    [notify, refreshWorkspace],
  );

  return { addTaskReminder, addStandaloneReminder, toggleReminder, removeReminder };
}
