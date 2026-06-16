import { writable } from "svelte/store";
import type { MapInfo, MapConfig, CursorCoords, MapSource } from "$lib/types";

export const mapSource = writable<MapSource>("offline");
export const mapCenter = writable<[number, number]>([-66.1568, -17.3895]);
export const mapZoom = writable(13);
export const mapLoaded = writable(false);

export const cursorCoords = writable<CursorCoords>({ lat: 0, lng: 0 });
export const cursorZoom = writable(0);

export const availableMaps = writable<MapInfo[]>([]);
export const currentMapPath = writable<string | null>(null);
export const currentMapConfig = writable<MapConfig | null>(null);
export const mapError = writable<string | null>(null);
