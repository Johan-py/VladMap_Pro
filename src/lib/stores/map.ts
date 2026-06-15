import { writable } from "svelte/store";

export const mapStyle = writable<"offline" | "online">("offline");
export const mapCenter = writable<[number, number]>([
  -66.1568, -17.3895,
]);
export const mapZoom = writable(13);
export const selectedMarkerId = writable<string | null>(null);
export const measurementMode = writable(false);
export const measurementPoints = writable<
  { lat: number; lng: number }[]
>([]);
export const measurementDistance = writable<number | null>(null);
