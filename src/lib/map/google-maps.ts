import { setOptions, importLibrary } from "@googlemaps/js-api-loader";

const API_KEY = import.meta.env.VITE_GOOGLE_MAPS_API_KEY;

let loaded = false;
let currentMap: google.maps.Map | null = null;
let currentContainer: HTMLElement | null = null;

function ensureLoaded(): void {
  if (!loaded) {
    setOptions({
      key: API_KEY || "",
      v: "weekly",
    });
    loaded = true;
  }
}

export async function createGoogleMap(
  container: HTMLElement,
  center: [number, number],
  zoom: number
): Promise<google.maps.Map> {
  if (!API_KEY) {
    throw new Error("VITE_GOOGLE_MAPS_API_KEY no está definida en .env");
  }

  currentContainer = container;
  ensureLoaded();

  const { Map } = await importLibrary("maps");

  currentMap = new Map(container, {
    center: { lat: center[1], lng: center[0] },
    zoom,
    mapTypeId: "roadmap",
    mapTypeControl: true,
    streetViewControl: true,
    fullscreenControl: true,
    zoomControl: true,
  });

  return currentMap;
}

export function destroyGoogleMap(): void {
  if (currentMap && currentContainer) {
    currentContainer.innerHTML = "";
  }
  currentMap = null;
  currentContainer = null;
}

export function getGoogleMap(): google.maps.Map | null {
  return currentMap;
}
