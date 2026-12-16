import { PlatformIcon } from "../components/PlatformIcon";
import { Bell, ChevronRight, CircleCheck, Plus, RefreshCw, UserRoundPlus } from "lucide-react";
import type { PlatformId, Task, WorkspaceData } from "../types";
import { accountName, compareTasks, deadlineDescription, deadlineTone, formatDateTime } from "../lib/format";
import { platformLabel } from "../lib/platform";
import { Button, EmptyState, Tag } from "../components/Primitives";
import type { ViewId } from "../components/AppShell";
import { StudySummary } from "../components/StudySummary";

export function OverviewView({
  data, onView, onOpenTask, onSyncAll, syncing, onAddAccount,
}: {
  data: WorkspaceData;
  onView: (view: ViewId) => void;
  onOpenTask: (task: Task) => void;
  onSyncAll: () => void;
  syncing: boolean;
  onAddAccount: (platform?: PlatformId) => void;
}) {
  const pending = data.tasks.filter((task) => task.status === "pending");
  const upcoming = pending.sort(compareTasks).slice(0, 5);
  const nextReminder = data.reminders.find((item) => item.enabled);
  return (
    <div className="overview">
      <StudySummary data={data} />
      <div className="overview-grid">
        <section className="surface upcoming">
          <header className="section-header">
            <h2>近期任务</h2>
            <button className="text-link" onClick={() => onView("tasks")}>
              查看全部 <ChevronRight size={15} />
            </button>
          </header>
          {upcoming.length ? upcoming.map((task) => {
            const account = data.accounts.find((item) => item.id === task.account_id);
            return (
              <button key={task.id} className="preview"
                aria-label={`打开${platformLabel(task.platform, data.platforms)}任务：${task.title}，${deadlineDescription(task.deadline)}`}
                onClick={() => onOpenTask(task)}>
                <PlatformIcon id={task.platform} label={platformLabel(task.platform, data.platforms)} />
                <span>
                  <strong>{task.title}</strong>
                  <small>
                    {task.course_name || platformLabel(task.platform, data.platforms)}
                    {account && " · " + accountName(account)}
                  </small>
                </span>
                <span className={`preview-time tone-${deadlineTone(task.deadline)}`}>
                  {task.deadline && formatDateTime(task.deadline)}
                  <small>{deadlineDescription(task.deadline)}</small>
                </span>
                <ChevronRight size={16} />
              </button>
            );
          }) : data.accounts.length ? (
            <EmptyState icon={<CircleCheck size={30} />} title="暂无待完成任务"
              description="同步账号，查看平台是否有新的作业。"
              action={<Button onClick={onSyncAll} disabled={syncing} icon={<RefreshCw size={15} />}>
                {syncing ? "同步中…" : "同步全部账号"}
              </Button>} />
          ) : (
            <EmptyState icon={<UserRoundPlus size={30} />} title="连接第一个学习平台"
              description="添加账号后，课程和作业会按截止时间排列在这里。"
              action={<Button onClick={() => onAddAccount()} icon={<Plus size={16} />}>添加学习账号</Button>} />
          )}
        </section>
        <section className="surface platforms">
          <header className="section-header">
            <h2>学习平台</h2>
            <button className="text-link" onClick={() => onView("accounts")}>
              管理账号 <ChevronRight size={15} />
            </button>
          </header>
          {data.platforms.map((platform) => {
            const linked = data.accounts.filter((item) => item.platform === platform.id);
            const count = pending.filter((task) => task.platform === platform.id).length;
            const busy = linked.some((account) => account.status === "refreshing");
            const ready = linked.every((account) => account.status === "ready");
            return (
              <button key={platform.id} className="platform-row"
                onClick={() => linked.length ? onView("accounts") : onAddAccount(platform.id)}>
                <PlatformIcon id={platform.id} label={platform.label} />
                <span>
                  <strong>{platform.label}</strong>
                  <small>{linked.length ? linked.length + " 个账号 · " + count + " 项待办" : "未连接"}</small>
                </span>
                {!linked.length ? <span className="connect"><Plus size={15} />连接</span>
                  : busy ? <Tag tone="accent" dot>同步中</Tag>
                  : ready ? <Tag tone="success" dot>已连接</Tag>
                  : <Tag tone="danger" dot>需处理</Tag>}
              </button>
            );
          })}
        </section>
      </div>
      <button className="surface reminder-preview" onClick={() => onView("reminders")}>
        <span className="reminder-row-icon"><Bell size={20} /></span>
        <span>
          <strong>{nextReminder ? "下一条提醒" : "设置学习提醒"}</strong>
          <small>{nextReminder
            ? formatDateTime(nextReminder.remind_at) + " · " + (nextReminder.title || nextReminder.task_title || "学习提醒")
            : "为作业截止时间或固定的学习计划设置提醒。"}</small>
        </span>
        <ChevronRight size={18} />
      </button>
    </div>
  );
}
