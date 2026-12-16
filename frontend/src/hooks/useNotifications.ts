import { useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useRef, useState } from "react";
import { isTauriRuntime } from "../capabilities";
import { workspaceQueryKey } from "../query";
import { isReminderPayload, REMINDER_EVENT, reminderToastMessage } from "../reminder-events";

type ToastState = {
  message: string;
  kind: "success" | "error" | "info";
};

export function useNotifications() {
  const queryClient = useQueryClient();
  const [toast, setToast] = useState<ToastState | null>(null);
  const toastTimer = useRef<number | undefined>(undefined);

  useEffect(
    () => () => {
      if (toastTimer.current !== undefined) window.clearTimeout(toastTimer.current);
    },
    [],
  );

  const notify = useCallback((message: string, kind: ToastState["kind"] = "success") => {
    if (toastTimer.current !== undefined) window.clearTimeout(toastTimer.current);
    setToast({ message, kind });
    toastTimer.current = window.setTimeout(() => setToast(null), 4200);
  }, []);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let disposed = false;
    let unlisten: (() => void) | undefined;
    void import("@tauri-apps/api/event")
      .then(({ listen }) =>
        listen<unknown>(REMINDER_EVENT, (event) => {
          if (disposed || !isReminderPayload(event.payload)) return;
          notify(reminderToastMessage(event.payload), "info");
          void queryClient.invalidateQueries({ queryKey: workspaceQueryKey });
        }),
      )
      .then((cleanup) => {
        if (disposed) cleanup();
        else unlisten = cleanup;
      })
      .catch(() => {
        // The desktop notification bridge is optional.
      });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [notify, queryClient]);

  return { toast, notify, dismiss: () => setToast(null) };
}
