// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { WorkspaceData } from "../types";
import { OverviewView } from "./OverviewView";

const empty: WorkspaceData = {
  platforms: [{ id: "unipus", label: "U校园" }, { id: "welearn", label: "WELearn" }],
  accounts: [],
  courses: [],
  tasks: [],
  completed: [],
  reminders: [],
  dashboard: {
    accounts: 0, courses: 0, pending: 0, due_soon: 0, reminders: 0,
    platforms: [], platform_checks: {}, next_tasks: [],
  },
};

function renderOverview() {
  const actions = {
    onView: vi.fn(), onAddAccount: vi.fn(), onOpenTask: vi.fn(), onSyncAll: vi.fn(),
  };
  render(<OverviewView data={empty} syncing={false} {...actions} />);
  return actions;
}

describe("first account setup", () => {
  afterEach(cleanup);

  it("opens account setup instead of trying to sync an empty workspace", () => {
    const actions = renderOverview();
    fireEvent.click(screen.getByRole("button", { name: "添加学习账号" }));
    expect(actions.onAddAccount).toHaveBeenCalledOnce();
    expect(actions.onSyncAll).not.toHaveBeenCalled();
  });

  it("preselects the chosen platform when connecting it from the overview", () => {
    const actions = renderOverview();
    fireEvent.click(screen.getByRole("button", { name: /WELearn/ }));
    expect(actions.onAddAccount).toHaveBeenCalledWith("welearn");
  });
});
