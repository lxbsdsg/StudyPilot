import type { Platform } from "../types";

export function platformLabel(platform: string, platforms: Platform[]) {
  return platforms.find((item) => item.id === platform)?.label || platform;
}
