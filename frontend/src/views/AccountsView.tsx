import { PlatformIcon } from "../components/PlatformIcon";
import { Plus, RefreshCw, ShieldCheck, Trash2, UserRoundPlus, Wifi } from "lucide-react";
import { useState } from "react";
import type { Account, Platform, WorkspaceData } from "../types";
import { accountName, formatTimestamp } from "../lib/format";
import { Button, EmptyState, IconButton, StatusMark, Tag } from "../components/Primitives";
import { platformLabel } from "../lib/platform";

export function AccountsView({
  data, onAdd, onRefresh, onDelete, syncing, pendingAccountId,
}: {
  data: WorkspaceData;
  onAdd: () => void;
  onRefresh: (account: Account) => Promise<void>;
  onDelete: (account: Account) => Promise<void>;
  syncing: boolean;
  pendingAccountId: string | null;
}) {
  return (
    <div className="accounts-view">
      <p className="list-intro">已添加 {data.accounts.length} 个账号。登录凭据加密保存在本机。</p>
      <section className="surface accounts-board">
        <header className="section-header">
          <div>
            <h3>学习账号</h3>
          </div>
          {data.accounts.length > 0 && (
            <span className="section-note">
              <Wifi size={15} />
              {data.accounts.filter((account) => account.status === "ready").length} 个状态正常
            </span>
          )}
        </header>
        {data.accounts.length ? (
          <div className="account-list">
            {data.accounts.map((account) => (
              <AccountRow
                key={account.id}
                account={account}
                platforms={data.platforms}
                onRefresh={() => onRefresh(account)}
                onDelete={() => onDelete(account)}
                busy={syncing || !!pendingAccountId}
                refreshing={pendingAccountId === account.id || syncing}
              />
            ))}
          </div>
        ) : (
          <EmptyState
            icon={<UserRoundPlus size={29} />}
            title="还没有连接学习账号"
            description="添加一个平台账号后，课程、作业和截止时间会汇总到这里。"
            action={
              <Button
                variant="secondary"
                size="small"
                icon={<Plus size={15} />}
                onClick={onAdd}
              >
                添加第一个账号
              </Button>
            }
          />
        )}
      </section>
    </div>
  );
}

function AccountRow({
  account,
  platforms,
  onRefresh,
  onDelete,
  refreshing,
  busy,
}: {
  account: Account;
  platforms: Platform[];
  onRefresh: () => Promise<void>;
  onDelete: () => Promise<void>;
  refreshing: boolean;
  busy: boolean;
}) {
  const [deleteBusy, setDeleteBusy] = useState(false);
  const executionMode = platforms.find((item) => item.id === account.platform)?.execution_mode;
  return (
    <article className="account-row">
      <PlatformIcon id={account.platform} label={platformLabel(account.platform, platforms)} />
      <div className="account-main">
        <div className="account-name-line">
          <strong>{accountName(account)}</strong>
          <Tag tone="neutral">{platformLabel(account.platform, platforms)}</Tag>
          {executionMode === "python-compatibility" && <Tag tone="warning">兼容模式</Tag>}
        </div>
        <small>
          {account.username}
          {account.school ? ` · ${account.school}` : ""}
        </small>
      </div>
      <div className="account-state">
        <StatusMark status={account.status} />
        <small>{account.last_refresh ? formatTimestamp(account.last_refresh) : "尚未完成同步"}</small>
      </div>
      {account.last_error ? (
        <div className="account-error" title={account.last_error}>
          {account.last_error}
        </div>
      ) : (
        <div className="account-ok">
          <ShieldCheck size={15} />
          凭据已加密
        </div>
      )}
      <div className="account-actions">
        <IconButton label="同步此账号" onClick={onRefresh} disabled={busy}>
          <RefreshCw size={17} className={refreshing ? "spin" : ""} />
        </IconButton>
        <IconButton
          label="删除账号"
          className="danger-icon"
          disabled={busy || deleteBusy}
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
