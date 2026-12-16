import { BellRing, Clock3, Pause, Play, Trash2 } from "lucide-react";
import { useState } from "react";
import type { Reminder, RepeatRule, WorkspaceData } from "../types";
import { accountName, formatDateTime, repeatRuleLabels } from "../lib/format";
import { EmptyState, IconButton, Tag } from "../components/Primitives";
import { ReminderForm } from "../components/ReminderForm";
import { platformLabel } from "../lib/platform";

export function RemindersView({
  data,
  onCreate,
  onToggle,
  onDelete,
}: {
  data: WorkspaceData;
  onCreate: (input: { title: string; remind_at: string; repeat_rule: RepeatRule }) => Promise<void>;
  onToggle: (reminder: Reminder) => Promise<void>;
  onDelete: (reminder: Reminder) => Promise<void>;
}) {
  const active = data.reminders.filter((reminder) => reminder.enabled);
  const linked = active.filter((reminder) => reminder.task_id).length;
  const routine = active.filter((reminder) => reminder.repeat_rule !== "once").length;

  return (
    <div className="reminders-view">
      <p className="list-intro">
        {active.length} 个已启用 · {linked} 个关联任务 · {routine} 个重复提醒
      </p>
      <div className="reminder-layout">
        <ReminderForm onCreate={onCreate} />
        <section className="surface reminder-board">
          <header className="section-header">
            <h3>全部提醒</h3>
          </header>
          {data.reminders.length ? (
            <div className="reminder-list">
              {data.reminders.map((reminder) => (
                <ReminderRow
                  key={reminder.id}
                  reminder={reminder}
                  platforms={data.platforms}
                  accounts={data.accounts}
                  onToggle={() => onToggle(reminder)}
                  onDelete={() => onDelete(reminder)}
                />
              ))}
            </div>
          ) : (
            <EmptyState
              icon={<BellRing size={29} />}
              title="还没有提醒计划"
              description="填写提醒内容和时间，创建后会在这里显示。"
            />
          )}
        </section>
      </div>
    </div>
  );
}

function ReminderRow({
  reminder,
  platforms,
  accounts,
  onToggle,
  onDelete,
}: {
  reminder: Reminder;
  platforms: WorkspaceData["platforms"];
  accounts: WorkspaceData["accounts"];
  onToggle: () => Promise<void>;
  onDelete: () => Promise<void>;
}) {
  const [toggleBusy, setToggleBusy] = useState(false);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const account = accounts.find((item) => item.id === reminder.account_id);
  const subtitle =
    reminder.platform && reminder.account_id
      ? `${platformLabel(reminder.platform, platforms)} · ${accountName(account)}`
      : reminder.repeat_rule === "once"
        ? "一次性个人提醒"
        : `固定计划 · ${repeatRuleLabels[reminder.repeat_rule]}`;
  return (
    <article className={`reminder-row ${reminder.enabled ? "" : "disabled"}`}>
      <span className="reminder-row-icon">
        <BellRing size={18} />
      </span>
      <div className="reminder-main">
        <strong>{reminder.title || reminder.task_title || "学习提醒"}</strong>
        <small>{subtitle}</small>
      </div>
      <div className="reminder-time">
        <span>
          <Clock3 size={14} />
          {formatDateTime(reminder.remind_at)}
        </span>
        <Tag tone={reminder.enabled ? "accent" : "neutral"}>
          {reminder.enabled ? repeatRuleLabels[reminder.repeat_rule] : "已停用"}
        </Tag>
      </div>
      <div className="reminder-actions">
        <IconButton
          label={reminder.enabled ? "停用提醒" : "启用提醒"}
          disabled={toggleBusy || deleteBusy}
          onClick={async () => {
            setToggleBusy(true);
            try {
              await onToggle();
            } finally {
              setToggleBusy(false);
            }
          }}
        >
          {reminder.enabled ? <Pause size={17} /> : <Play size={17} />}
        </IconButton>
        <IconButton
          label="删除提醒"
          className="danger-icon"
          disabled={toggleBusy || deleteBusy}
          onClick={async () => {
            setDeleteBusy(true);
            try {
              await onDelete();
            } finally {
              setDeleteBusy(false);
            }
          }}
        >
          <Trash2 size={17} />
        </IconButton>
      </div>
    </article>
  );
}
