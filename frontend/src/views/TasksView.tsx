import { ArrowUpDown, CheckCircle2, FileSearch, Filter, ListFilter } from "lucide-react";
import { useMemo, useState } from "react";
import type { Task, TaskStatus, WorkspaceData } from "../types";
import { accountName, filterAndSortTasks, type TaskFilter, type TaskSortMode } from "../lib/format";
import { platformLabel } from "../lib/platform";
import { Button, EmptyState } from "../components/Primitives";
import { PigaiLookup } from "../components/PigaiLookup";
import { SearchBox } from "../components/SearchBox";
import { TaskRow } from "../components/TaskRow";

export function TasksView({
  data,
  onOpenTask,
  onStatus,
  onRemind,
  onLookup,
}: {
  data: WorkspaceData;
  onOpenTask: (task: Task) => void;
  onStatus: (task: Task, status: TaskStatus) => void;
  onRemind: (task: Task) => void;
  onLookup: (accountId: string, essayId: string) => Promise<void>;
}) {
  const [platformFilter, setPlatformFilter] = useState("");
  const [accountFilter, setAccountFilter] = useState("");
  const [statusFilter, setStatusFilter] = useState<TaskFilter>("pending");
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<TaskSortMode>("deadline");
  const [filtersOpen, setFiltersOpen] = useState(false);
  const [lookupOpen, setLookupOpen] = useState(false);
  function resetFilters() {
    setPlatformFilter("");
    setAccountFilter("");
    setStatusFilter("pending");
  }

  const filtered = useMemo(
    () =>
      filterAndSortTasks(data.tasks, {
        status: statusFilter,
        platform: platformFilter,
        accountId: accountFilter,
        query,
        sort,
      }),
    [accountFilter, data.tasks, platformFilter, query, sort, statusFilter],
  );
  const activeFilters = [platformFilter, accountFilter, statusFilter !== "pending"].filter(Boolean).length;
  const pigaiAccounts = data.accounts.filter((account) => account.platform === "pigai");
  return (
    <div className="tasks-view">
      <section className="list-intro">
        <div>
          <p>
            {data.tasks.filter((task) => task.status === "pending").length} 项任务等待处理，
            {data.dashboard.due_soon} 项在三天内截止。
          </p>
        </div>
        {pigaiAccounts.length > 0 && (
          <Button
            variant="secondary"
            icon={<FileSearch size={16} />}
            aria-expanded={lookupOpen}
            onClick={() => setLookupOpen(!lookupOpen)}
          >
            按作文号查询
          </Button>
        )}
      </section>
      {lookupOpen && (
        <PigaiLookup accounts={pigaiAccounts} onLookup={onLookup} />
      )}
      <section className="surface task-board">
        <div className="task-toolbar">
          <SearchBox label="搜索课程、任务或来源" value={query} onChange={setQuery} />
          <div className="toolbar-segment" role="group" aria-label="任务状态">
            {[
              ["pending", "待完成"],
              ["all", "全部"],
              ["ignored", "已忽略"],
            ].map(([value, label]) => (
              <button
                key={value}
                aria-pressed={statusFilter === value}
                className={statusFilter === value ? "selected" : ""}
                onClick={() => setStatusFilter(value as TaskFilter)}
              >
                {label}
              </button>
            ))}
          </div>
          <button
            className={`toolbar-button ${activeFilters ? "has-filter" : ""}`}
            aria-expanded={filtersOpen}
            onClick={() => setFiltersOpen(!filtersOpen)}
          >
            <Filter size={16} />
            <span>筛选</span>
            {activeFilters > 0 && <b>{activeFilters}</b>}
          </button>
          <label className="sort-select">
            <ArrowUpDown size={15} />
            <select
              value={sort}
              onChange={(event) => setSort(event.target.value as TaskSortMode)}
              aria-label="任务排序"
            >
              <option value="deadline">截止时间</option>
              <option value="updated">最近更新</option>
              <option value="title">任务名称</option>
            </select>
          </label>
        </div>
        <div className={`filter-drawer ${filtersOpen ? "open" : ""}`}>
          <label>
            <span>学习平台</span>
            <select value={platformFilter} onChange={(event) => setPlatformFilter(event.target.value)}>
              <option value="">全部平台</option>
              {data.platforms.map((platform) => (
                <option key={platform.id} value={platform.id}>
                  {platform.label}
                </option>
              ))}
            </select>
          </label>
          <label>
            <span>学习账号</span>
            <select value={accountFilter} onChange={(event) => setAccountFilter(event.target.value)}>
              <option value="">全部账号</option>
              {data.accounts.map((account) => (
                <option key={account.id} value={account.id}>
                  {accountName(account)} · {platformLabel(account.platform, data.platforms)}
                </option>
              ))}
            </select>
          </label>
          <button className="clear-filters" onClick={resetFilters}>
            重置筛选
          </button>
        </div>
        <div className="list-toolbar-caption">
          <span>
            <ListFilter size={15} />
            {filtered.length} 项结果
          </span>
          {activeFilters > 0 && (
            <button onClick={resetFilters}>
              清除筛选
            </button>
          )}
        </div>
        {filtered.length ? (
          <>
            <div className="task-list-head">
              <span>任务</span>
              <span>课程与来源</span>
              <span>截止时间</span>
              <span>状态</span>
              <span>操作</span>
            </div>
            <div className="task-list">
              {filtered.map((task) => (
                <TaskRow
                  key={task.id}
                  task={task}
                  account={data.accounts.find((account) => account.id === task.account_id)}
                  platforms={data.platforms}
                  onOpen={() => onOpenTask(task)}
                  onStatus={onStatus}
                  onRemind={() => onRemind(task)}
                />
              ))}
            </div>
          </>
        ) : (
          <EmptyState
            icon={<CheckCircle2 size={28} />}
            title={query || activeFilters ? "没有符合条件的任务" : "当前没有待完成任务"}
            description={
              query || activeFilters
                ? "换一个关键词或清除筛选条件后再试。"
                : "同步学习账号后，新的课程与作业会出现在这里。"
            }
            action={
              query || activeFilters ? (
                <Button
                  size="small"
                  onClick={() => {
                    setQuery("");
                    resetFilters();
                  }}
                >
                  重置筛选
                </Button>
              ) : undefined
            }
          />
        )}
      </section>
    </div>
  );
}
