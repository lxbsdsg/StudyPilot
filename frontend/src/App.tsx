import { useState } from "react";
import { AppShell, Brand, type ViewId } from "./components/AppShell";
import { AccountForm } from "./components/AccountForm";
import { TaskReminderDialog } from "./components/TaskReminderDialog";
import { ErrorState, LoadingState, Toast } from "./components/Primitives";
import { readError, useActionContext } from "./hooks/actions";
import { useNotifications } from "./hooks/useNotifications";
import { useAccountActions } from "./hooks/useAccountActions";
import { useReminderActions } from "./hooks/useReminderActions";
import { useTaskActions } from "./hooks/useTaskActions";
import { useWorkspace } from "./query";
import type { PlatformId, Task } from "./types";
import { AccountsView } from "./views/AccountsView";
import { CompletedView } from "./views/CompletedView";
import { OverviewView } from "./views/OverviewView";
import { RemindersView } from "./views/RemindersView";
import { TasksView } from "./views/TasksView";

export function App() {
  const workspace = useWorkspace();
  const [view, setView] = useState<ViewId>("overview");
  const [accountPlatform, setAccountPlatform] = useState<PlatformId | null>(null);
  const [reminderTask, setReminderTask] = useState<Task | null>(null);
  const { toast, notify, dismiss } = useNotifications();
  const context = useActionContext(notify);
  const accounts = useAccountActions(context);
  const tasks = useTaskActions(context);
  const reminders = useReminderActions(context);

  if (!workspace.data) {
    return (
      <div className="boot-screen">
        <Brand />
        {workspace.isPending ? <LoadingState /> : (
          <ErrorState
            message={readError(workspace.error, "无法加载本地学习数据")}
            onRetry={() => void workspace.refetch()}
          />
        )}
      </div>
    );
  }

  const data = workspace.data;
  const syncing = accounts.syncing || !!accounts.refreshingAccountId;
  const addAccount = (platform = data.platforms[0]?.id ?? "unipus") => setAccountPlatform(platform);
  let content;
  switch (view) {
    case "overview":
      content = (
        <OverviewView data={data} onView={setView} onOpenTask={tasks.open}
          onSyncAll={accounts.syncAll} syncing={syncing} onAddAccount={addAccount} />
      );
      break;
    case "tasks":
      content = (
        <TasksView data={data} onOpenTask={tasks.open} onStatus={tasks.changeTaskStatus}
          onRemind={setReminderTask} onLookup={tasks.lookupEssay} />
      );
      break;
    case "completed":
      content = <CompletedView data={data} onOpen={tasks.open} onRestore={tasks.restoreCompleted} />;
      break;
    case "accounts":
      content = (
        <AccountsView data={data} onAdd={() => addAccount()} onRefresh={accounts.syncAccount}
          onDelete={accounts.removeAccount} syncing={accounts.syncing}
          pendingAccountId={accounts.refreshingAccountId} />
      );
      break;
    case "reminders":
      content = (
        <RemindersView data={data} onCreate={reminders.addStandaloneReminder}
          onToggle={reminders.toggleReminder} onDelete={reminders.removeReminder} />
      );
  }

  return (
    <>
      <AppShell view={view} onView={setView} data={data} syncing={syncing}
        fetching={workspace.isFetching} onSyncAll={accounts.syncAll} onAddAccount={() => addAccount()}>
        {workspace.isError && (
          <ErrorState message={readError(workspace.error, "无法更新本地数据")}
            onRetry={() => void workspace.refetch()} />
        )}
        {content}
      </AppShell>
      {accountPlatform && (
        <AccountForm platforms={data.platforms} initialPlatform={accountPlatform}
          onAdd={accounts.createAccountAndSync} onCancel={() => setAccountPlatform(null)} />
      )}
      {reminderTask && (
        <TaskReminderDialog task={reminderTask} onClose={() => setReminderTask(null)}
          onSubmit={(input) => reminders.addTaskReminder(reminderTask, input)} />
      )}
      {toast && <Toast {...toast} onClose={dismiss} />}
    </>
  );
}
