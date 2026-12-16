import { useCallback } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { workspaceQueryKey } from "../query";
import type { useNotifications } from "./useNotifications";

export function useActionContext(notify: ReturnType<typeof useNotifications>["notify"]) {
  const queryClient = useQueryClient();
  const refreshWorkspace = useCallback(
    () => queryClient.invalidateQueries({ queryKey: workspaceQueryKey }),
    [queryClient],
  );
  return { notify, refreshWorkspace };
}

export type ActionContext = ReturnType<typeof useActionContext>;

export function readError(error: unknown, fallback: string) {
  if (typeof error === "string" && error) return error;
  return error instanceof Error && error.message ? error.message : fallback;
}
