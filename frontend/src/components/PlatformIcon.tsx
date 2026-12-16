import type { PlatformId } from "../types";

export function PlatformIcon({ id, label }: { id: PlatformId; label: string }) {
  return (
    <span className={`platform-icon platform-${id}`} aria-hidden="true">
      {label.slice(0, 1)}
    </span>
  );
}
