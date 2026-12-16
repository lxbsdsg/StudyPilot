import { PlatformIcon } from "./PlatformIcon";
import { BellPlus, Check, Clock3, ExternalLink, EyeOff } from "lucide-react";
import type { Task, TaskStatus, WorkspaceData } from "../types";
import { accountName, deadlineDescription, deadlineTone, formatDateTime, taskSource } from "../lib/format";
import { platformLabel } from "../lib/platform";
import { Button, Tag } from "./Primitives";

export function TaskRow({
  task,
  account,
  platforms,
  onOpen,
  onStatus,
  onRemind,
}: {
  task: Task;
  account?: WorkspaceData["accounts"][number];
  platforms: WorkspaceData["platforms"];
  onOpen: () => void;
  onStatus: (task: Task, status: TaskStatus) => void;
  onRemind: () => void;
}) {
  const tone = deadlineTone(task.deadline);
  return (
    <article className={`task-row ${task.status !== "pending" ? "task-row-muted" : ""}`}>
      <div className="task-row-title">
        <PlatformIcon id={task.platform} label={platformLabel(task.platform, platforms)} />
        <div>
          <strong>{task.title}</strong>
          <small>
            {platformLabel(task.platform, platforms)}
            {account ? ` · ${accountName(account)}` : ""}
          </small>
        </div>
      </div>
      <div className="task-course">
        <strong>{task.course_name || "未分类"}</strong>
        <small>{taskSource(task)}</small>
      </div>
      <div className={`task-deadline tone-${tone}`}>
        <span>
          <Clock3 size={14} />
          {formatDateTime(task.deadline)}
        </span>
        <small>{deadlineDescription(task.deadline)}</small>
      </div>
      <div className="task-status">
        {task.status === "pending" ? (
          <Tag tone="accent" dot>待完成</Tag>
        ) : task.status === "ignored" ? (
          <Tag tone="neutral">已忽略</Tag>
        ) : (
          <Tag tone="success">已完成</Tag>
        )}
      </div>
      <div className="task-actions">
        <button className="icon-action open" title="打开平台" aria-label="打开学习任务" onClick={onOpen}>
          <ExternalLink size={16} />
        </button>
        {task.status === "pending" && (
          <>
            <button className="icon-action" title="设置提醒" aria-label="设置任务提醒" onClick={onRemind}>
              <BellPlus size={16} />
            </button>
            <button
              className="icon-action complete"
              title="标记已完成"
              aria-label="标记任务已完成"
              onClick={() => onStatus(task, "completed")}
            >
              <Check size={17} />
            </button>
            <button
              className="icon-action"
              title="忽略任务"
              aria-label="忽略任务"
              onClick={() => onStatus(task, "ignored")}
            >
              <EyeOff size={16} />
            </button>
          </>
        )}
        {task.status !== "pending" && (
          <Button size="small" variant="secondary" onClick={() => onStatus(task, "pending")}>
            恢复
          </Button>
        )}
      </div>
    </article>
  );
}
