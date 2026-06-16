import { writable } from "svelte/store";

export const notification = writable<{
  type: "success" | "error" | "info";
  message: string;
} | null>(null);

export function notify(
  type: "success" | "error" | "info",
  message: string
) {
  notification.set({ type, message });
  setTimeout(() => notification.set(null), 3000);
}
