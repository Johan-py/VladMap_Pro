import { writable } from "svelte/store";

export const sidebarOpen = writable(true);
export const showProjectForm = writable(false);
export const showProjectDetail = writable(false);
export const editingProjectId = writable<string | null>(null);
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
