import {
  Bell, CircleCheck, CloudCheck, LayoutGrid, ListTodo, PanelLeft,
  Plus, RefreshCw, Send, UsersRound,
} from "lucide-react";
import { useLayoutEffect, useState, type ReactNode } from "react";
import { formatTimestamp } from "../lib/format";
import type { WorkspaceData } from "../types";
import { Button, IconButton } from "./Primitives";

const pages = [
  { id: "overview", label: "总览", title: "学习总览", icon: LayoutGrid },
  { id: "tasks", label: "任务", title: "学习任务", icon: ListTodo },
  { id: "completed", label: "已完成", title: "已完成", icon: CircleCheck },
  { id: "reminders", label: "提醒", title: "提醒计划", icon: Bell },
  { id: "accounts", label: "账号", title: "账号管理", icon: UsersRound },
] as const;

export type ViewId = typeof pages[number]["id"];

export function Brand() {
  return (
    <div className="brand">
      <span className="brand-mark"><Send size={22} /></span>
      StudyPilot
    </div>
  );
}

export function AppShell({
  view, onView, data, syncing, fetching, onSyncAll, onAddAccount, children,
}: {
  view: ViewId;
  onView: (view: ViewId) => void;
  data: WorkspaceData;
  syncing: boolean;
  fetching: boolean;
  onSyncAll: () => void;
  onAddAccount: () => void;
  children: ReactNode;
}) {
  const [compact, setCompact] = useState(false);
  useLayoutEffect(() => {
    window.scrollTo(0, 0);
  }, [view]);

  const latest = Math.max(0, ...data.accounts.map((account) => account.last_refresh));
  const counts: Partial<Record<ViewId, number>> = {
    tasks: data.dashboard.pending,
    completed: data.completed.length,
    reminders: data.reminders.filter((item) => item.enabled).length,
  };
  const title = pages.find((page) => page.id === view)?.title;
  return (
    <div className={compact ? "app-shell compact" : "app-shell"}>
      <aside className="sidebar">
        <Brand />
        <nav aria-label="主导航">
          {pages.map(({ id, label, title, icon: Icon }) => (
            <button key={id} data-view={id} title={title} aria-label={title}
              aria-current={view === id ? "page" : undefined} onClick={() => onView(id)}>
              <Icon size={20} strokeWidth={1.85} />
              <span className="wide-label">{title}</span>
              <span className="short-label">{label}</span>
              {!!counts[id] && <span className="count">{counts[id]}</span>}
            </button>
          ))}
        </nav>
        <div className="local-status">
          <CloudCheck size={19} />
          <div>
            <strong>本地学习数据</strong>
            <small>{syncing ? "同步中…" : latest ? "上次同步 " + formatTimestamp(latest) : "尚未同步"}</small>
          </div>
        </div>
      </aside>
      <main>
        <header className="topbar">
          <IconButton label={compact ? "展开侧栏" : "收起侧栏"} className="sidebar-toggle"
            aria-expanded={!compact} onClick={() => setCompact(!compact)}>
            <PanelLeft size={19} />
          </IconButton>
          <h1 aria-live="polite">{title}</h1>
          {data.accounts.length > 0 && (
            <Button onClick={onSyncAll} disabled={syncing} aria-label="同步全部账号"
              className="sync" icon={<RefreshCw size={16} className={syncing ? "spin" : ""} />}>
              <span>{syncing ? "同步中…" : "同步全部"}</span>
            </Button>
          )}
          <Button variant="primary" onClick={onAddAccount} icon={<Plus size={18} />}>添加账号</Button>
          {fetching && <span role="status" className="refreshing-line" aria-label="正在更新学习数据" />}
        </header>
        <div className="view-content" key={view}>{children}</div>
      </main>
    </div>
  );
}
